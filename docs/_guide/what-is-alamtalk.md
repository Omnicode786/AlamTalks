---
title: What is AlamTalk?
description: Why AlamTalk exists, what it supports, and its current limitations.
redirect_from:
  - /what-is-fastsapp/
nav_order: 0
seo:
  title: What is AlamTalk? An Open-Source WhatsApp Client
---

## Why I'm building Alam Talk

I'm **Muzammil Alam**. I'm building Alam Talk because I want a desktop
messaging app that feels responsive, lets me arrange conversations naturally,
and pays attention to the small interactions I use every day.

I want us to be able to improve the tools we depend on instead of waiting for
every improvement to become a company's priority. The source is open, and I
welcome people who want to test, fix, translate, or document it with me.
[Find a way to contribute]({{ '/contributing/' | relative_url }}).

Alam Talk is a native WhatsApp client written in Rust with
[egui](https://www.egui.rs) and [fastframe](https://fastframe.dev). It connects
through [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust), with no
embedded browser engine. The current release pipeline verifies Windows x64;
Linux and macOS source support are retained.

Performance is a development priority. Historical Linux measurements are
[documented separately]({{ '/benchmarks/' | relative_url }}); they are not
measurements of the current Windows build.

<img class="VPImage dark" src="{{ '/screenshot.png' | relative_url }}" alt="AlamTalk showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview" width="1800" height="1360">
<img class="VPImage light" src="{{ '/screenshot-light.png' | relative_url }}" alt="AlamTalk showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview" width="1800" height="1360">

## What it does

- **Stores your chats.** AlamTalk links as a companion device and stores
  messages in an encrypted SQLite file per account. History remains after
  restart, and older messages are fetched from your phone as you scroll.
- **Sends common message types.** Send formatted text, replies, edits,
  reactions, forwards, pictures, files, stickers, GIFs, and recorded voice
  messages. You can add captions to attachments and send one photo as a
  WhatsApp view-once message.
- **Makes calls.** Place and answer one-to-one voice and video calls, with
  mute, camera and a choice of microphone, speaker and camera, and see every
  call, group calls included, in its chat and on the Calls page.
  [Calls](/using-alamtalk/#calls).
- **Plays media in the chat.** Voice messages, videos, round video messages,
  GIFs, animated WebP and supported Lottie stickers, and the sound of audio stickers play in place. H.264 videos in MP4 files play
  after downloading to the local cache; other formats open in your system
  player. [Download limits and playback controls](/using-alamtalk/#videos-and-photos).
- **Uses interactive messages.** Business templates show their text, images,
  and options. Reply buttons and simple lists send the selected response with
  a quote, web links open in your browser, and copy-code buttons use the clipboard. [See examples and limitations](/using-alamtalk/#interactive-messages).
- **Uses consistent names.** Address-book names take priority over public
  WhatsApp profile names for chats, mentions, replies, and notifications.
- **Runs in the background.** Closing the window keeps AlamTalk in the system
  tray. Notifications can show the chat picture and open the chat at the
  message they announced. Supported desktops show the unread count on the app
  icon in the taskbar or the macOS Dock; on Windows, the count appears while the window
  has a taskbar button. Muting a chat also mutes it on your phone.
- **Keeps several numbers.** Link more than one WhatsApp number and switch
  between them in one window.
- **Keeps chats private on this computer.** The archive is encrypted with a
  key in your OS keyring, locked chats stay hidden behind a local code, and an
  optional app lock hides the whole window behind a password.
- **Copies message text.** Select part of a message or copy across messages
  with the time, date, and sender included.

## What it does not do yet

These are current implementation limits, not permanent product exclusions.
Feature requests can be discussed within the project's
[product boundaries](https://github.com/Omnicode786/alam-ki-chats/blob/main/CONTRIBUTING.md#before-opening-an-issue).
AlamTalk does not currently support:

- Creating call links and screen sharing; status posts, creating new
  communities, and publishing to channels. Group calls work, as an experiment
  (see the guide).
- Playing videos outside the supported H.264 MP4 format in the app; they open
  in your system player. Attachments over 64 MiB download only when you click
  them, never automatically.
- Interactive forms, payments, shopping flows, carousel selections, or forwarding
  interactive messages. Use these in WhatsApp Web or on your phone. Embedded
  videos, documents, and templates without readable text
  also need another client.

For per-feature implementation and verification status, read the
[feature support guide]({{ '/compatibility/' | relative_url }}).
The public Alam Talk version series starts at **0.0.01**. Older version numbers
in historical measurements describe earlier development baselines.

When reporting [an issue](https://github.com/Omnicode786/alam-ki-chats/issues), include
what happened, what you expected, and when it happened. This helps match the
problem to the log in the state directory.

## Account safety

AlamTalk is an **unofficial** client. Using it may be against WhatsApp's terms
of service. It uses WhatsApp's companion-device protocol, sends normal
receipts, and does not automate or send messages in bulk. WhatsApp may still
restrict accounts that use unofficial clients. Use an official client if you
cannot accept that risk.

## Prior art

AlamTalk connects through
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust), which grew out
of the [whatsmeow](https://github.com/tulir/whatsmeow) lineage. WhatsApp
Web defines the companion-device model. The desktop interface builds on
[fastframe](https://fastframe.dev) and [egui](https://www.egui.rs). The
repository's license and third-party notices preserve the required attribution
for the code and libraries used by this independent project.

AlamTalk is an independent project, not affiliated with or endorsed by
WhatsApp LLC or Meta. WhatsApp is a trademark of WhatsApp LLC.
