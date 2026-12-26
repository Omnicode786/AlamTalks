//! Windows toast text input for a manual reply while the resident app runs.
//! Routing stays in App; no account identifiers or message keys enter the XML.

use super::{ReplyText, Stop};
use crate::settings::NotificationSound;
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::{IPropertyValue, TypedEventHandler};
use windows::UI::Notifications::{
    ToastActivatedEventArgs, ToastDismissalReason, ToastNotification, ToastNotificationManager,
};
use windows::core::{HSTRING, IInspectable, Interface, Ref};

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text
        .chars()
        .filter(|character| !character.is_control() || matches!(*character, '\n' | '\r' | '\t'))
    {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn xml(
    title: &str,
    body: &str,
    locale: crate::i18n::Locale,
    sound: &NotificationSound,
    picture: Option<&std::path::Path>,
) -> String {
    let title = escape(title);
    let body = escape(body);
    let placeholder = escape(&crate::i18n::gettext(locale, "Type a reply…"));
    let send = escape(&crate::i18n::gettext(locale, "Send"));
    let image = picture
        .and_then(|path| reqwest::Url::from_file_path(path).ok())
        .map(|url| {
            format!(
                "<image placement=\"appLogoOverride\" hint-crop=\"circle\" src=\"{}\"/>",
                escape(url.as_str())
            )
        })
        .unwrap_or_default();
    let audio = if *sound == NotificationSound::System {
        "<audio src=\"ms-winsoundevent:Notification.IM\"/>"
    } else {
        "<audio silent=\"true\"/>"
    };
    format!(
        "<toast launch=\"open\"><visual><binding template=\"ToastGeneric\">{image}<text>{title}</text><text>{body}</text></binding></visual><actions><input id=\"reply\" type=\"text\" placeHolderContent=\"{placeholder}\"/><action content=\"{send}\" arguments=\"reply\" activationType=\"background\" hint-inputId=\"reply\"/></actions>{audio}</toast>"
    )
}

enum Answer {
    Open,
    Reply(ReplyText),
    Dismissed,
    Failed,
}

struct Observers {
    toast: ToastNotification,
    activated: i64,
    dismissed: Option<i64>,
    failed: Option<i64>,
}

impl Drop for Observers {
    fn drop(&mut self) {
        let _ = self.toast.RemoveActivated(self.activated);
        if let Some(token) = self.dismissed {
            let _ = self.toast.RemoveDismissed(token);
        }
        if let Some(token) = self.failed {
            let _ = self.toast.RemoveFailed(token);
        }
    }
}

/// None means no click; Some(None) opens the chat; Some(Some(text)) submits
/// only the text explicitly entered by the person in this notification.
pub(super) async fn present(
    title: &str,
    body: &str,
    locale: crate::i18n::Locale,
    sound: &NotificationSound,
    picture: Option<&std::path::Path>,
    cancelled: &mut tokio::sync::oneshot::Receiver<Stop>,
    may_wait: bool,
) -> Result<Option<Option<ReplyText>>, ()> {
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { windows::Win32::System::WinRT::RoUninitialize() };
        }
    }
    unsafe {
        windows::Win32::System::WinRT::RoInitialize(
            windows::Win32::System::WinRT::RO_INIT_MULTITHREADED,
        )
    }
    .map_err(|_| ())?;
    let _apartment = Apartment;
    let document = XmlDocument::new().map_err(|_| ())?;
    document
        .LoadXml(&HSTRING::from(xml(title, body, locale, sound, picture)))
        .map_err(|_| ())?;
    let toast = ToastNotification::CreateToastNotification(&document).map_err(|_| ())?;
    let (answers, mut received) = tokio::sync::mpsc::unbounded_channel();
    let activated = answers.clone();
    let token = toast
        .Activated(&TypedEventHandler::new(
            move |_, arguments: Ref<'_, IInspectable>| {
                let Some(arguments) = arguments
                    .as_ref()
                    .and_then(|value| value.cast::<ToastActivatedEventArgs>().ok())
                else {
                    return Ok(());
                };
                let action = arguments.Arguments()?.to_string();
                if action == "reply" {
                    let text = arguments
                        .UserInput()?
                        .Lookup(&HSTRING::from("reply"))?
                        .cast::<IPropertyValue>()?
                        .GetString()?
                        .to_string();
                    if let Some(text) = ReplyText::new(text) {
                        let _ = activated.send(Answer::Reply(text));
                    }
                } else if action == "open" || action.is_empty() {
                    let _ = activated.send(Answer::Open);
                }
                Ok(())
            },
        ))
        .map_err(|_| ())?;
    let mut observed = Observers {
        toast,
        activated: token,
        dismissed: None,
        failed: None,
    };
    let dismissed = answers.clone();
    observed.dismissed = Some(
        observed
            .toast
            .Dismissed(&TypedEventHandler::new(
                move |_, args: Ref<'_, windows::UI::Notifications::ToastDismissedEventArgs>| {
                    if let Some(args) = args.as_ref()
                        && args.Reason()? != ToastDismissalReason::TimedOut
                    {
                        let _ = dismissed.send(Answer::Dismissed);
                    }
                    Ok(())
                },
            ))
            .map_err(|_| ())?,
    );
    observed.failed = Some(
        observed
            .toast
            .Failed(&TypedEventHandler::new(move |_, _| {
                let _ = answers.send(Answer::Failed);
                Ok(())
            }))
            .map_err(|_| ())?,
    );
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(
        super::notification_app_id(),
    ))
    .map_err(|_| ())?;
    notifier.Show(&observed.toast).map_err(|_| ())?;
    if !may_wait {
        return Ok(None);
    }
    tokio::select! {
        biased;
        stop = cancelled => {
            if stop != Ok(Stop::Release) { let _ = notifier.Hide(&observed.toast); }
            Ok(None)
        }
        answer = received.recv() => match answer {
            Some(Answer::Open) => Ok(Some(None)),
            Some(Answer::Reply(text)) => Ok(Some(Some(text))),
            Some(Answer::Failed) => Err(()),
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_input_xml_escapes_content_and_keeps_routing_outside_xml() {
        let text = xml(
            "A & B",
            "<message> \"hello\"\0",
            crate::i18n::Locale::English,
            &NotificationSound::None,
            None,
        );
        assert!(text.contains("A &amp; B"));
        assert!(text.contains("&lt;message&gt; &quot;hello&quot;"));
        assert!(text.contains("hint-inputId=\"reply\""));
        assert!(!text.contains('\0'));
        assert!(!text.contains("whatsapp.net"));
        assert!(text.contains("silent=\"true\""));
    }
}
