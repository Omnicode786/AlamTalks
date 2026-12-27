---
title: Feature support and known limits
description: What Alam Talk supports, what is still experimental, and which Windows checks have passed.
nav_order: 6
---

## What to expect

I'm building Alam Talk around everyday desktop messaging. If something below
doesn't work on your computer, I'd like a report with the version and steps
you followed. The [troubleshooting guide]({{ '/troubleshooting/' | relative_url }})
explains what to include.

| Area | Support and limits |
| --- | --- |
| Messaging | Text, replies, edits, reactions, media, voice messages, polls, and search use the existing WhatsApp protocol library. Compatibility can change with the service. |
| Workspace | A detached chat shares its account's connection. Selecting that contact in the main list docks it again. Tabs and split panes are available. |
| Files and forwarding | Internal reference forwarding, multiple selection, bulk downloads, and native file dragging are implemented. Locked, read-only, or otherwise unauthorized destinations are rejected. |
| Notifications | Windows notifications can accept a manual reply while the application is running. Restricted and locked chats still enforce their send rules. |
| Accounts and storage | Accounts keep separate sessions, archives, settings, and caches. Encrypted archives need their original OS keyring entries for recovery. |
| Rendering | The UI uses GPU-backed OpenGL rendering. This does not mean video encoding or decoding is hardware accelerated, or establish a particular frame rate. |
| Calls | Voice and video use the existing calling engine. Group calls are experimental. Live incoming/outgoing calls, device quality, and simultaneous-call behavior need dedicated testing. |
| Updates | Compatible installations can verify and install newer signed GitHub Releases. Real portable and installer upgrades, first-window startup, signature rejection, and failed-start rollback have passed with synthetic fixtures. |
| Platforms | The current distribution pipeline verifies Windows x64. Linux and macOS source support is retained; that pipeline does not verify their packages. |

## Current limits

- Screen sharing and hardware video codecs are not implemented.
- Update downloads use full compressed packages, not differential patches.
- Windows Authenticode signing is not configured. The update manifest's
  publisher signature is a separate verification mechanism.
- Native playback depends on the format. Unsupported videos open in the system
  player. Large attachments follow the download preferences and limits described
  in the [user guide]({{ '/using-alamtalk/' | relative_url }}).
- Interactive forms, payments, shopping flows, and some business message types
  still require an official client. See the guide's interactive-message section.
- Live linked-account upgrades, a complete accessibility audit, multi-monitor
  interaction tests, and hardware frame-time measurements are separate from
  automated tests. I don't treat a successful build as evidence for those.

## Checked Windows build

Build **0.0.01**, source revision `3b20908`, passed the
[complete Windows workflow](https://github.com/Omnicode786/alam-ki-chats/actions/runs/52157812476):
formatting, strict Clippy, default-feature and all-feature tests, documentation,
release compilation, packaging, installer smoke tests, signing, and real-package
upgrade and rollback checks. The upgrade fixtures kept their synthetic session,
archive, settings, and media files unchanged.

The test uses synthetic data rather than personal WhatsApp accounts. That lets
us check installation and recovery without publishing anyone's messages or keys.
It does not establish live service compatibility or performance on every device.

## Help improve support

Missing support is a useful place to contribute. Start with
[Build Alam Talk with me]({{ '/contributing/' | relative_url }}) and explain the
workflow you want to improve. Protocol changes belong in `whatsapp-rust`; app
changes should preserve existing sessions and working behavior.
