---
title: Download
description: Install Alam Talk for Windows.
nav_order: 1
---

The current Windows build is **0.0.01**. I'm Muzammil Alam, and I welcome
feedback from anyone testing it. See
[Build Alam Talk with me]({{ '/contributing/' | relative_url }}) for ways to help.

## Download {{ site.alamtalk_version }}

| Package | Download |
| --- | --- |
| Windows x64 installer | [AlamTalk-Setup-x64.exe](https://github.com/Omnicode786/alam-ki-chats/releases/download/v{{ site.alamtalk_version }}/AlamTalk-Setup-x64.exe), 29.8 MiB |
| Windows x64 portable ZIP | [AlamTalk-Portable-x64.zip](https://github.com/Omnicode786/alam-ki-chats/releases/download/v{{ site.alamtalk_version }}/AlamTalk-Portable-x64.zip), 37.3 MiB |

These are public downloads. You do not need a GitHub account. Read the
[release notes and signed checksums](https://github.com/Omnicode786/alam-ki-chats/releases/tag/v{{ site.alamtalk_version }})
for the tested revision and known limits.

## Windows x64

Run **AlamTalk-Setup-x64.exe** from the downloaded package. It installs per user
without administrator rights. Install over an
existing Alam Talk copy to retain the existing profile and linked accounts.

For a copy without an installer, extract the complete
**AlamTalk-Portable-x64.zip** before starting `AlamTalk.exe`. Keep the supplied
DLLs and `alamtalk-portable.txt` beside it so runtime loading and portable update
detection work correctly.

Signed package checksums are included as `checksums.txt` and
`checksums.txt.sig`. The in-app updater verifies these against its trusted
publisher key before installing. This signature is separate from Windows
Authenticode signing, which is not configured for the current installer.

See [Automatic updates]({{ '/automatic-updates/' | relative_url }}) for signed background downloads,
restart installation and recovery. Existing update preferences are preserved.
For first launch and phone linking, follow
[Getting started]({{ '/getting-started/' | relative_url }}).

## Other systems and source builds

The source retains Linux and macOS support and packaging templates. The current
release pipeline verifies Windows x64; other platform packages are not represented
as tested or published by this pipeline. Build instructions and source are in the
[development guide](https://github.com/Omnicode786/alam-ki-chats/blob/main/DEVELOPMENT.md).

## Development builds

Newer candidates may be available from successful runs of the
[signed Windows workflow](https://github.com/Omnicode786/alam-ki-chats/actions/workflows/release.yml).
Under **Artifacts**, download **AlamTalk-Signed-Windows-x64** and extract it.
Actions downloads require a GitHub sign-in and are retained for seven days.
A candidate is not a published update until it appears in GitHub Releases.
