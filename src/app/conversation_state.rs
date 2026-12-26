//! Move-only conversation interaction state, separate from account connections.
//!
//! Slots swap their small owners into the existing renderer. Message archives,
//! contacts, account backends and protocol connections remain in App::accounts.

use super::*;

pub struct ConversationUiState {
    pub(super) composer_undo_epoch: u64,
    pub(super) actions: Vec<Action>,
    pub(super) toasts: Vec<Toast>,
    pub(super) announcer: crate::announcer::Announcer,
    pub(super) window_focused: bool,
    pub(super) message_cursor: HashMap<ChatId, String>,
    pub(super) label_name: String,
    pub(super) label_color: String,
    pub(super) label_editing: Option<(String, String)>,
    pub(super) announced_offline: bool,
    pub(super) announced_connecting: bool,
    pub(super) reply_when_loaded: Option<(ChatId, String)>,
    pub(super) poll_draft: crate::model::PollDraft,
    pub(super) location_draft: String,
    pub(super) poll_creating: bool,
    pub(super) contact_edit: Option<(String, String)>,
    pub(super) new_contact_phone: String,
    pub(super) new_contact_name: String,
    pub(super) new_contact_last: String,
    pub(super) new_contact_pending: bool,
    pub(super) new_contact_request: Option<u64>,
    pub(super) new_contact_dialog_request: Option<u64>,
    pub(super) new_group: Option<crate::new_group::Draft>,
    pub(super) new_group_request: Option<u64>,
    pub(super) composer: String,
    pub(super) composer_mentions: Vec<ComposerMention>,
    pub(super) composer_preview: Option<ComposerPreview>,
    pub(super) preview_typed_at: Option<f64>,
    pub(super) preview_seen: Option<(AccountId, Option<ChatId>, String)>,
    pub(super) preview_staged: bool,
    pub(super) emoji_start: Option<usize>,
    pub(super) emoji_selected: usize,
    pub(super) mention_start: Option<usize>,
    pub(super) mention_selected: usize,
    pub(super) reply_to: Option<crate::model::ReplyTarget>,
    pub(super) editing: Option<String>,
    pub(super) composing: bool,
    pub(super) last_keystroke: Option<Instant>,
    pub(super) chat_search_open: bool,
    pub(super) chat_search: String,
    pub(super) chat_search_hits: Vec<Message>,
    pub(super) chat_search_truncated: bool,
    pub(super) chat_search_pending: bool,
    pub(super) chat_search_selected: Option<usize>,
    pub(super) chat_search_day: Option<jiff::civil::Date>,
    pub(super) chat_search_month: jiff::civil::Date,
    pub(super) chat_search_calendar: bool,
    pub(super) focus_chat_search: bool,
    pub(super) info: Option<InfoPanel>,
    pub(super) info_media: Option<ChatMedia>,
    pub(super) info_media_pending: bool,
    pub(super) info_media_stale: bool,
    pub(super) info_textures: HashSet<String>,
    pub(super) info_uris: Vec<String>,
    pub(super) info_released: Vec<String>,
    pub(super) info_media_request: u64,
    pub(super) info_media_failed: bool,
    pub(super) info_members: Option<(ChatId, Vec<(String, String)>)>,
    pub(super) info_member_search: String,
    pub(super) info_expanded: InfoExpanded,
    pub(super) info_invite: Option<(ChatId, crate::group_admin::LinkState)>,
    pub(super) info_focus: Option<InfoFocus>,
    pub(super) unread_divider: Option<UnreadDivider>,
    pub(super) selection: Option<(ChatId, Vec<String>)>,
    pub(super) selection_anchor: Option<String>,
    pub(super) sweep: Option<Sweep>,
    pub(super) dropping: bool,
    pub(super) paste_keys: PasteKeys,
    pub(super) pending_paste: Option<PendingPaste>,
    pub(super) picker: Option<PickerTab>,
    pub(super) picker_anchor: Option<egui::Rect>,
    pub(super) picker_search: String,
    pub(super) picker_recent: Option<Vec<String>>,
    pub(super) picker_focus: bool,
    pub(super) reaction_target: Option<(ChatId, String)>,
    pub(super) reaction_anchor: Option<egui::Rect>,
    pub(super) reaction_beside_menu: bool,
    pub(super) open_message_menu: Option<(ChatId, String)>,
    pub(super) reaction_from_list: bool,
    pub(super) emoji_jump: Option<&'static str>,
    pub(super) pending: Vec<Staged>,
    pub(super) pending_view_once: bool,
    pub(super) composer_tools_open: bool,
    pub(super) pending_follow: Option<PendingFollow>,
    pub(super) image_preview: Option<PreviewState>,
    pub(super) motion_playing: Option<(ChatId, String)>,
    pub(super) sticker_view: Option<crate::image_preview::StickerPreview>,
    pub(super) viewer_media: Vec<crate::model::MediaItem>,
    pub(super) viewer_media_chat: Option<ChatId>,
    pub(super) viewer_media_state: HashMap<String, MediaState>,
    pub(super) gif_query: String,
    pub(super) gif_results: Vec<Gif>,
    pub(super) gif_next_offset: Option<usize>,
    pub(super) gif_request: u64,
    pub(super) gif_requested: HashSet<String>,
    pub(super) gif_pending: bool,
    pub(super) gif_error: Option<GifError>,
    pub(super) sticker_shelf: StickerShelf,
    pub(super) sticker_search: String,
    pub(super) sticker_pack_name: String,
    pub(super) scrolling: fastframe_scroll::Scrolling,
    pub(super) scroll_route: ScrollRoute,
    pub(super) dialog: Option<Dialog>,
    pub(super) forward_search: String,
    pub(super) forward_recipients: Vec<ChatId>,
    pub(super) forward_reviewing: bool,
    pub(super) forward_limit: usize,
    pub(super) group_name_edit: Option<String>,
    pub(super) group_description_edit: Option<String>,
    pub(super) sidebar_visible: bool,
    pub(super) prefilled: Option<(ChatId, String)>,
    pub(super) focus_composer: bool,
    pub(super) scroll_to_bottom: bool,
    pub(super) scroll_to_bottom_forced: bool,
    pub(super) at_bottom: bool,
    pub(super) jump_highlight: Option<JumpHighlight>,
    pub(super) scroll_page: Option<Scroll>,
    pub(super) scroll_anchor: Option<String>,
    pub(super) cursor_followed: Option<(ChatId, String)>,
    pub(super) reveal_cursor: bool,
    pub(super) messages_focused: bool,
    pub(super) focus_messages: bool,
    pub(super) list_focus_deferred: Option<ChatId>,
    pub(super) player: Player,
    pub(super) video: crate::video::Player,
    pub(super) video_chat: Option<ChatId>,
    pub(super) video_status: Option<String>,
    pub(super) video_wanted: Option<(ChatId, String)>,
    pub(super) voice_chat: Option<ChatId>,
    pub(super) voice_clip_chat: Option<ChatId>,
    pub(super) voice_wanted: Option<(ChatId, String, Instant)>,
    pub(super) recording: Option<Recorder>,
    pub(super) unsent_voice: Option<(ChatId, Vec<f32>)>,
    pub(super) media_hold: Option<crate::media_pause::Hold>,
    pub(super) copy_rows: std::sync::Arc<std::sync::Mutex<Vec<crate::transcript::Row>>>,
    pub(super) selection_view: std::sync::Arc<std::sync::Mutex<Option<egui::Rect>>>,
    pub(super) camera: Option<crate::camera::Viewfinder>,
    pub(super) camera_chat: Option<(AccountId, ChatId)>,
    pub(super) camera_texture: Option<CallTexture>,
    pub(super) picture_edit: Option<crate::model::PictureEdit>,
    pub(super) picture_inspecting: Option<AttachmentId>,
    pub(super) picture_edit_followed: Option<bool>,
    pub(super) picture_applying:
        std::collections::HashMap<AttachmentId, crate::model::PictureOrigin>,
    pub(super) picture_origins:
        std::collections::HashMap<AttachmentId, crate::model::PictureOrigin>,
    pub(super) picture_texture: Option<(usize, egui::TextureHandle)>,
    pub(super) sticker_picture_request: Option<u64>,
    pub(super) sticker_draft: Option<crate::model::StickerDraft>,
    pub(super) sticker_preview: Option<(StickerPack, String)>,
    pub(super) sticker_preview_pending: bool,
    pub(super) sticker_pack_created: Option<String>,
    pub(super) page: Page,
    pub(super) receipts_watch: Option<(ChatId, String)>,
    pub(super) receipts_owner: Option<String>,
    pub(super) message_receipts: Option<crate::model::MessageReceipts>,
    pub(super) draft_checkpoint: crate::recovery::DraftCheckpoint,
}

impl ConversationUiState {
    pub fn new(waker: Waker) -> Self {
        Self {
            composer_undo_epoch: 0,
            actions: Vec::new(),
            toasts: Vec::new(),
            announcer: Default::default(),
            window_focused: false,
            message_cursor: HashMap::new(),
            label_name: String::new(),
            label_color: crate::archive::DEFAULT_COLOR.to_owned(),
            label_editing: None,
            announced_offline: false,
            announced_connecting: false,
            reply_when_loaded: None,
            poll_draft: Default::default(),
            location_draft: String::new(),
            poll_creating: false,
            contact_edit: None,
            new_contact_phone: String::new(),
            new_contact_name: String::new(),
            new_contact_last: String::new(),
            new_contact_pending: false,
            new_contact_request: None,
            new_contact_dialog_request: None,
            new_group: None,
            new_group_request: None,
            composer: String::new(),
            composer_mentions: Vec::new(),
            composer_preview: None,
            preview_typed_at: None,
            preview_seen: None,
            preview_staged: false,
            emoji_start: None,
            emoji_selected: 0,
            mention_start: None,
            mention_selected: 0,
            reply_to: None,
            editing: None,
            composing: false,
            last_keystroke: None,
            chat_search_open: false,
            chat_search: String::new(),
            chat_search_hits: Vec::new(),
            chat_search_truncated: false,
            chat_search_pending: false,
            chat_search_selected: None,
            chat_search_day: None,
            chat_search_month: crate::util::today(),
            chat_search_calendar: false,
            focus_chat_search: false,
            info: None,
            info_media: None,
            info_media_pending: false,
            info_media_stale: false,
            info_textures: HashSet::new(),
            info_uris: Vec::new(),
            info_released: Vec::new(),
            info_media_request: 0,
            info_media_failed: false,
            info_members: None,
            info_member_search: String::new(),
            info_expanded: InfoExpanded::default(),
            info_invite: None,
            info_focus: None,
            unread_divider: None,
            selection: None,
            selection_anchor: None,
            sweep: None,
            dropping: false,
            paste_keys: PasteKeys::default(),
            pending_paste: None,
            picker: None,
            picker_anchor: None,
            picker_search: String::new(),
            picker_recent: None,
            picker_focus: false,
            reaction_target: None,
            reaction_anchor: None,
            reaction_beside_menu: false,
            open_message_menu: None,
            reaction_from_list: false,
            emoji_jump: None,
            pending: Vec::new(),
            pending_view_once: false,
            composer_tools_open: false,
            pending_follow: None,
            image_preview: None,
            motion_playing: None,
            sticker_view: None,
            viewer_media: Vec::new(),
            viewer_media_chat: None,
            viewer_media_state: HashMap::new(),
            gif_query: String::new(),
            gif_results: Vec::new(),
            gif_next_offset: None,
            gif_request: 0,
            gif_requested: HashSet::new(),
            gif_pending: false,
            gif_error: None,
            sticker_shelf: StickerShelf::default(),
            sticker_search: String::new(),
            sticker_pack_name: String::new(),
            scrolling: fastframe_scroll::Scrolling::default(),
            scroll_route: ScrollRoute::default(),
            dialog: None,
            forward_search: String::new(),
            forward_recipients: Vec::new(),
            forward_reviewing: false,
            forward_limit: crate::model::FORWARD_LIMIT,
            group_name_edit: None,
            group_description_edit: None,
            sidebar_visible: true,
            prefilled: None,
            focus_composer: false,
            scroll_to_bottom: true,
            scroll_to_bottom_forced: false,
            at_bottom: true,
            jump_highlight: None,
            scroll_page: None,
            scroll_anchor: None,
            cursor_followed: None,
            reveal_cursor: false,
            messages_focused: false,
            focus_messages: false,
            list_focus_deferred: None,
            player: Player::new(waker.clone()),
            video: crate::video::Player::new(waker.clone()),
            video_chat: None,
            video_status: None,
            video_wanted: None,
            voice_chat: None,
            voice_clip_chat: None,
            voice_wanted: None,
            recording: None,
            unsent_voice: None,
            media_hold: None,
            copy_rows: Default::default(),
            selection_view: Default::default(),
            camera: None,
            camera_chat: None,
            camera_texture: None,
            picture_edit: None,
            picture_inspecting: None,
            picture_edit_followed: None,
            picture_applying: Default::default(),
            picture_origins: Default::default(),
            picture_texture: None,
            sticker_picture_request: None,
            sticker_draft: None,
            sticker_preview: None,
            sticker_preview_pending: false,
            sticker_pack_created: None,
            page: Page::Chats,
            receipts_watch: None,
            receipts_owner: None,
            message_receipts: None,
            draft_checkpoint: Default::default(),
        }
    }

    /// Exchange ownership of view state without cloning message or media data.
    pub fn swap_with(&mut self, app: &mut App) {
        let active = app.active;
        std::mem::swap(&mut self.composer_undo_epoch, &mut app.composer_undo_epoch);
        std::mem::swap(&mut self.actions, &mut app.actions);
        std::mem::swap(&mut self.toasts, &mut app.toasts);
        std::mem::swap(&mut self.announcer, &mut app.announcer);
        std::mem::swap(&mut self.window_focused, &mut app.window_focused);
        std::mem::swap(&mut self.message_cursor, &mut app.message_cursor);
        std::mem::swap(&mut self.label_name, &mut app.label_name);
        std::mem::swap(&mut self.label_color, &mut app.label_color);
        std::mem::swap(&mut self.label_editing, &mut app.label_editing);
        std::mem::swap(&mut self.announced_offline, &mut app.announced_offline);
        std::mem::swap(
            &mut self.announced_connecting,
            &mut app.announced_connecting,
        );
        std::mem::swap(
            &mut self.reply_when_loaded,
            &mut app.accounts[active].reply_when_loaded,
        );
        std::mem::swap(&mut self.poll_draft, &mut app.accounts[active].poll_draft);
        std::mem::swap(
            &mut self.location_draft,
            &mut app.accounts[active].location_draft,
        );
        std::mem::swap(
            &mut self.poll_creating,
            &mut app.accounts[active].poll_creating,
        );
        std::mem::swap(
            &mut self.contact_edit,
            &mut app.accounts[active].contact_edit,
        );
        std::mem::swap(
            &mut self.new_contact_phone,
            &mut app.accounts[active].new_contact_phone,
        );
        std::mem::swap(
            &mut self.new_contact_name,
            &mut app.accounts[active].new_contact_name,
        );
        std::mem::swap(
            &mut self.new_contact_last,
            &mut app.accounts[active].new_contact_last,
        );
        std::mem::swap(
            &mut self.new_contact_pending,
            &mut app.accounts[active].new_contact_pending,
        );
        std::mem::swap(
            &mut self.new_contact_request,
            &mut app.accounts[active].new_contact_request,
        );
        std::mem::swap(
            &mut self.new_contact_dialog_request,
            &mut app.accounts[active].new_contact_dialog_request,
        );
        std::mem::swap(&mut self.new_group, &mut app.accounts[active].new_group);
        std::mem::swap(
            &mut self.new_group_request,
            &mut app.accounts[active].new_group_request,
        );
        std::mem::swap(&mut self.composer, &mut app.composer);
        std::mem::swap(&mut self.composer_mentions, &mut app.composer_mentions);
        std::mem::swap(&mut self.composer_preview, &mut app.composer_preview);
        std::mem::swap(&mut self.preview_typed_at, &mut app.preview_typed_at);
        std::mem::swap(&mut self.preview_seen, &mut app.preview_seen);
        std::mem::swap(&mut self.preview_staged, &mut app.preview_staged);
        std::mem::swap(&mut self.emoji_start, &mut app.emoji_start);
        std::mem::swap(&mut self.emoji_selected, &mut app.emoji_selected);
        std::mem::swap(&mut self.mention_start, &mut app.mention_start);
        std::mem::swap(&mut self.mention_selected, &mut app.mention_selected);
        std::mem::swap(&mut self.reply_to, &mut app.reply_to);
        std::mem::swap(&mut self.editing, &mut app.editing);
        std::mem::swap(&mut self.composing, &mut app.composing);
        std::mem::swap(&mut self.last_keystroke, &mut app.last_keystroke);
        std::mem::swap(&mut self.chat_search_open, &mut app.chat_search_open);
        std::mem::swap(&mut self.chat_search, &mut app.chat_search);
        std::mem::swap(&mut self.chat_search_hits, &mut app.chat_search_hits);
        std::mem::swap(
            &mut self.chat_search_truncated,
            &mut app.chat_search_truncated,
        );
        std::mem::swap(&mut self.chat_search_pending, &mut app.chat_search_pending);
        std::mem::swap(
            &mut self.chat_search_selected,
            &mut app.chat_search_selected,
        );
        std::mem::swap(&mut self.chat_search_day, &mut app.chat_search_day);
        std::mem::swap(&mut self.chat_search_month, &mut app.chat_search_month);
        std::mem::swap(
            &mut self.chat_search_calendar,
            &mut app.chat_search_calendar,
        );
        std::mem::swap(&mut self.focus_chat_search, &mut app.focus_chat_search);
        std::mem::swap(&mut self.info, &mut app.info);
        std::mem::swap(&mut self.info_media, &mut app.info_media);
        std::mem::swap(&mut self.info_media_pending, &mut app.info_media_pending);
        std::mem::swap(&mut self.info_media_stale, &mut app.info_media_stale);
        std::mem::swap(&mut self.info_textures, &mut app.info_textures);
        std::mem::swap(&mut self.info_uris, &mut app.info_uris);
        std::mem::swap(&mut self.info_released, &mut app.info_released);
        std::mem::swap(&mut self.info_media_request, &mut app.info_media_request);
        std::mem::swap(&mut self.info_media_failed, &mut app.info_media_failed);
        std::mem::swap(&mut self.info_members, &mut app.info_members);
        std::mem::swap(&mut self.info_member_search, &mut app.info_member_search);
        std::mem::swap(&mut self.info_expanded, &mut app.info_expanded);
        std::mem::swap(&mut self.info_invite, &mut app.info_invite);
        std::mem::swap(&mut self.info_focus, &mut app.info_focus);
        std::mem::swap(&mut self.unread_divider, &mut app.unread_divider);
        std::mem::swap(&mut self.selection, &mut app.selection);
        std::mem::swap(&mut self.selection_anchor, &mut app.selection_anchor);
        std::mem::swap(&mut self.sweep, &mut app.sweep);
        std::mem::swap(&mut self.dropping, &mut app.dropping);
        std::mem::swap(&mut self.paste_keys, &mut app.paste_keys);
        std::mem::swap(&mut self.pending_paste, &mut app.pending_paste);
        std::mem::swap(&mut self.picker, &mut app.picker);
        std::mem::swap(&mut self.picker_anchor, &mut app.picker_anchor);
        std::mem::swap(&mut self.picker_search, &mut app.picker_search);
        std::mem::swap(&mut self.picker_recent, &mut app.picker_recent);
        std::mem::swap(&mut self.picker_focus, &mut app.picker_focus);
        std::mem::swap(&mut self.reaction_target, &mut app.reaction_target);
        std::mem::swap(&mut self.reaction_anchor, &mut app.reaction_anchor);
        std::mem::swap(
            &mut self.reaction_beside_menu,
            &mut app.reaction_beside_menu,
        );
        std::mem::swap(&mut self.open_message_menu, &mut app.open_message_menu);
        std::mem::swap(&mut self.reaction_from_list, &mut app.reaction_from_list);
        std::mem::swap(&mut self.emoji_jump, &mut app.emoji_jump);
        std::mem::swap(&mut self.pending, &mut app.pending);
        std::mem::swap(&mut self.pending_view_once, &mut app.pending_view_once);
        std::mem::swap(&mut self.composer_tools_open, &mut app.composer_tools_open);
        std::mem::swap(&mut self.pending_follow, &mut app.pending_follow);
        std::mem::swap(&mut self.image_preview, &mut app.image_preview);
        std::mem::swap(&mut self.motion_playing, &mut app.motion_playing);
        std::mem::swap(&mut self.sticker_view, &mut app.sticker_view);
        std::mem::swap(&mut self.viewer_media, &mut app.viewer_media);
        std::mem::swap(&mut self.viewer_media_chat, &mut app.viewer_media_chat);
        std::mem::swap(&mut self.viewer_media_state, &mut app.viewer_media_state);
        std::mem::swap(&mut self.gif_query, &mut app.gif_query);
        std::mem::swap(&mut self.gif_results, &mut app.gif_results);
        std::mem::swap(&mut self.gif_next_offset, &mut app.gif_next_offset);
        std::mem::swap(&mut self.gif_request, &mut app.gif_request);
        std::mem::swap(&mut self.gif_requested, &mut app.gif_requested);
        std::mem::swap(&mut self.gif_pending, &mut app.gif_pending);
        std::mem::swap(&mut self.gif_error, &mut app.gif_error);
        std::mem::swap(&mut self.sticker_shelf, &mut app.sticker_shelf);
        std::mem::swap(&mut self.sticker_search, &mut app.sticker_search);
        std::mem::swap(&mut self.sticker_pack_name, &mut app.sticker_pack_name);
        std::mem::swap(&mut self.scrolling, &mut app.scrolling);
        std::mem::swap(&mut self.scroll_route, &mut app.scroll_route);
        std::mem::swap(&mut self.dialog, &mut app.dialog);
        std::mem::swap(&mut self.forward_search, &mut app.forward_search);
        std::mem::swap(&mut self.forward_recipients, &mut app.forward_recipients);
        std::mem::swap(&mut self.forward_reviewing, &mut app.forward_reviewing);
        std::mem::swap(&mut self.forward_limit, &mut app.forward_limit);
        std::mem::swap(&mut self.group_name_edit, &mut app.group_name_edit);
        std::mem::swap(
            &mut self.group_description_edit,
            &mut app.group_description_edit,
        );
        std::mem::swap(&mut self.sidebar_visible, &mut app.sidebar_visible);
        std::mem::swap(&mut self.prefilled, &mut app.prefilled);
        std::mem::swap(&mut self.focus_composer, &mut app.focus_composer);
        std::mem::swap(&mut self.scroll_to_bottom, &mut app.scroll_to_bottom);
        std::mem::swap(
            &mut self.scroll_to_bottom_forced,
            &mut app.scroll_to_bottom_forced,
        );
        std::mem::swap(&mut self.at_bottom, &mut app.at_bottom);
        std::mem::swap(&mut self.jump_highlight, &mut app.jump_highlight);
        std::mem::swap(&mut self.scroll_page, &mut app.scroll_page);
        std::mem::swap(&mut self.scroll_anchor, &mut app.scroll_anchor);
        std::mem::swap(&mut self.cursor_followed, &mut app.cursor_followed);
        std::mem::swap(&mut self.reveal_cursor, &mut app.reveal_cursor);
        std::mem::swap(&mut self.messages_focused, &mut app.messages_focused);
        std::mem::swap(&mut self.focus_messages, &mut app.focus_messages);
        std::mem::swap(&mut self.list_focus_deferred, &mut app.list_focus_deferred);
        std::mem::swap(&mut self.player, &mut app.player);
        std::mem::swap(&mut self.video, &mut app.video);
        std::mem::swap(&mut self.video_chat, &mut app.video_chat);
        std::mem::swap(&mut self.video_status, &mut app.video_status);
        std::mem::swap(&mut self.video_wanted, &mut app.video_wanted);
        std::mem::swap(&mut self.voice_chat, &mut app.voice_chat);
        std::mem::swap(&mut self.voice_clip_chat, &mut app.voice_clip_chat);
        std::mem::swap(&mut self.voice_wanted, &mut app.voice_wanted);
        std::mem::swap(&mut self.recording, &mut app.recording);
        std::mem::swap(&mut self.unsent_voice, &mut app.unsent_voice);
        std::mem::swap(&mut self.media_hold, &mut app.media_hold);
        std::mem::swap(&mut self.copy_rows, &mut app.copy_rows);
        std::mem::swap(&mut self.selection_view, &mut app.selection_view);
        std::mem::swap(&mut self.camera, &mut app.camera);
        std::mem::swap(&mut self.camera_chat, &mut app.camera_chat);
        std::mem::swap(&mut self.camera_texture, &mut app.camera_texture);
        std::mem::swap(&mut self.picture_edit, &mut app.picture_edit);
        std::mem::swap(&mut self.picture_inspecting, &mut app.picture_inspecting);
        std::mem::swap(
            &mut self.picture_edit_followed,
            &mut app.picture_edit_followed,
        );
        std::mem::swap(&mut self.picture_applying, &mut app.picture_applying);
        std::mem::swap(&mut self.picture_origins, &mut app.picture_origins);
        std::mem::swap(&mut self.picture_texture, &mut app.picture_texture);
        std::mem::swap(
            &mut self.sticker_picture_request,
            &mut app.sticker_picture_request,
        );
        std::mem::swap(&mut self.sticker_draft, &mut app.sticker_draft);
        std::mem::swap(&mut self.sticker_preview, &mut app.sticker_preview);
        std::mem::swap(
            &mut self.sticker_preview_pending,
            &mut app.sticker_preview_pending,
        );
        std::mem::swap(
            &mut self.sticker_pack_created,
            &mut app.sticker_pack_created,
        );
        std::mem::swap(&mut self.page, &mut app.page);
        std::mem::swap(&mut self.receipts_watch, &mut app.receipts_watch);
        std::mem::swap(&mut self.receipts_owner, &mut app.receipts_owner);
        std::mem::swap(&mut self.message_receipts, &mut app.message_receipts);
        std::mem::swap(&mut self.draft_checkpoint, &mut app.draft_checkpoint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swapping_views_preserves_drafts_and_never_replaces_the_backend() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _events) = App::headless(AppDirs::under(root.path()), Settings::default());
        let backend = &app.accounts[0].backend as *const Backend;
        app.composer = "main draft".into();
        let mut detached = ConversationUiState::new(app.waker.clone());
        detached.swap_with(&mut app);
        assert!(app.composer.is_empty());
        app.composer = "detached draft".into();
        app.reply_to = Some("synthetic-message".to_owned().into());
        detached.swap_with(&mut app);
        assert_eq!(app.composer, "main draft");
        assert_eq!(detached.composer, "detached draft");
        assert!(app.reply_to.is_none());
        assert!(detached.reply_to.is_some());
        assert_eq!(&app.accounts[0].backend as *const Backend, backend);
        assert_eq!(app.accounts.len(), 1);
    }
}
