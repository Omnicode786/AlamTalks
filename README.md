# Alam Talk

A native WhatsApp desktop client, built in Rust and improved in the open.

**Made with love by Muzammil Alam.**

[Website and guides](https://omnicode786.github.io/alam-ki-chats/) ·
[Download](https://omnicode786.github.io/alam-ki-chats/download/) ·
[Contribute](CONTRIBUTING.md) ·
[Report a bug](https://github.com/Omnicode786/alam-ki-chats/issues/new/choose)

## Why I'm building this

I'm **Muzammil Alam**, and I'm building Alam Talk because I want everyday
desktop messaging to feel fast, comfortable, and thoughtfully made.

I don't want the improvements we need to depend entirely on a company's
priorities. If something feels slow, awkward, or unfinished, I want us to be
able to understand it, fix it, and share that improvement with everyone.
That's why I'm developing this project in public.

I'm asking you to help me make it better. You don't have to write Rust to
contribute. Test a build, explain a frustrating interaction, improve a guide,
translate a screen, or send a focused fix. Every thoughtful contribution is
appreciated, and contributors should receive credit for their work.

## What you can do

| Everyday need | In Alam Talk |
| --- | --- |
| Stay in the conversation | Text, replies, edits, reactions, voice messages, attachments, search, and locally stored history. |
| Arrange your workspace | Detach a single chat, use tabs or split panes, and return a detached chat to the main window by selecting its contact. Account connections stay shared. |
| Move messages and media | Internal drag-to-forward, multiple selection, bulk actions, and native file dragging to and from other applications. |
| Keep useful things close | Local pins, bookmarks, saved searches, an attachment library, and configurable shortcuts. |
| Use more than one account | Separate account sessions, archives, settings, and media caches. |
| Make the desktop feel responsive | GPU-rendered interface, background media work, bounded caching, reduced-motion support, and a reduced-resource option. |
| Reply where you are | Notification reply support and double-click message reply, subject to desktop integration and message permissions. |
| Stay current | Signed update downloads, restart installation, and failed-start recovery for compatible installations. |

Read the [user guide](https://omnicode786.github.io/alam-ki-chats/using-alamtalk/)
for controls and workflows. The
[feature support guide](docs/_reference/compatibility.md) distinguishes implemented
features, unsupported capabilities, and checks that still need real devices or
authorized accounts. Voice and video calling use the existing protocol engine;
live compatibility and device quality still need dedicated testing.

## Download and install

The current Windows build is **0.0.01**. Package metadata uses the equivalent
Rust version `0.0.1`.

1. Open the [download guide](https://omnicode786.github.io/alam-ki-chats/download/).
2. Choose `AlamTalk-Setup-x64.exe` for a per-user installation, or extract the
   complete `AlamTalk-Portable-x64.zip` for a portable copy.
3. Launch Alam Talk and link your account through WhatsApp's **Linked devices**.

Download the [Windows installer](https://github.com/Omnicode786/alam-ki-chats/releases/download/v0.0.01/AlamTalk-Setup-x64.exe)
or [portable ZIP](https://github.com/Omnicode786/alam-ki-chats/releases/download/v0.0.01/AlamTalk-Portable-x64.zip).
Public downloads do not require a GitHub account. The
[release page](https://github.com/Omnicode786/alam-ki-chats/releases/tag/v0.0.01)
has the notes and signed checksums.

The Windows pipeline checks formatting, Clippy, automated tests, documentation,
release compilation, package identity, and installation. It also signs package
checksums and tests real portable upgrades, installer upgrades, rejection of an
invalid signature, and failed-start rollback with synthetic profile fixtures.
These checks don't establish live WhatsApp compatibility or performance on every
computer. Windows Authenticode signing is not configured.

The current distribution pipeline verifies **Windows x64**. Linux and macOS
source support and packaging are retained; this Windows workflow does not
produce verified releases for those systems.

## Updates and your data

Compatible builds check for newer GitHub Releases and can download verified
updates in the background. Installation runs when you choose **Restart to
update**, quit, or next start the app. A newer signed release must be published
before existing installations can discover it. Read the
[automatic update guide](https://omnicode786.github.io/alam-ki-chats/automatic-updates/)
for settings, signature checks, and recovery limits.

On Windows, profiles live under `%LOCALAPPDATA%\AlamTalk`, separately from the
installed program. Settings, account state, and cached media use separate
subfolders. A custom profile can be selected with:

```powershell
.\AlamTalk.exe --data-dir "D:\AlamTalkProfile"
```

This selects a profile location; it does not move an existing profile. Keep
account keys and complete account folders together when planning recovery.
See [settings and files](https://omnicode786.github.io/alam-ki-chats/settings-and-files/)
before changing or removing profile files.

## Help me build the next version

Start with [Contributing](CONTRIBUTING.md). I've included ways to help without
code, what makes a useful bug report, and how to prepare a change for review.
For development prerequisites, demo commands, and the checks used in CI, see
[Development](DEVELOPMENT.md).

I especially welcome reproducible performance reports, accessibility feedback,
careful testing of drag and drop, and improvements to documentation. A small,
well-explained contribution is a great place to start. If you're unsure where
to help, open an issue describing what interests you and we can work out a
useful first step.

## Privacy, dependencies, and license

Alam Talk connects through
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and uses
[egui](https://github.com/emilk/egui) and
[fastframe](https://github.com/crmne/fastframe) for its native desktop interface.
It does not introduce telemetry or an Alam Talk-hosted messaging backend.

This is an independent, unofficial client, with no affiliation with or
endorsement from WhatsApp or Meta. Service compatibility can change, and using
an unofficial client can carry account restrictions. Never include real chats,
phone numbers, QR codes, or session files in public reports.

Alam Talk is available under the [MIT License](LICENSE). Original copyright
notices and required dependency attributions are preserved in the license and
[third-party notices](THIRD-PARTY-NOTICES.md).
