---
title: Automatic updates
description: How Alam Talk discovers, verifies, installs, and recovers from signed updates while preserving its profile.
nav_order: 5
---

## Check and download

Alam Talk checks GitHub Releases at startup and once a day while running.
New installations download signed updates automatically in the background.
Settings retains choices made in an earlier version. Under System, enable
Check for updates and Download updates automatically to use this behavior.
The installed version and Check for updates now are available in Settings.

Only a newer published GitHub Release with the expected signed packages is
offered. A successful Actions build alone does not publish an update. The
current version series begins at **0.0.01**; package metadata uses `0.0.1`.

## Install when you're ready

An update banner shows progress, then Restart to update. You can continue chatting:
the downloaded update also installs when you Quit or next start the app. Closing
the window while background mode is enabled keeps the process running in the tray.
The updater does not restart an active conversation on a timer.

## Verification and recovery

Before installation, the updater verifies the publisher signature on the
checksum manifest and checks the downloaded package's integrity. An invalid
signature or changed payload is rejected. This protects the in-app update
path; it is separate from Windows Authenticode signing, which is not currently
configured.

The installation identity and folder stay the same. Linked account databases,
OS keyring entries, settings, conversations and media remain in the existing
profile. If installation or startup fails, the helper restores the previous
executable. Automatic retries pause after recovery; check Settings for a fix.

Executable rollback does not recreate deleted data or account keys, and it
is not a general downgrade mechanism for database schemas. An encrypted
archive snapshot needs its matching account key. Do not replace or delete
profile files to troubleshoot an update. See
[settings and files]({{ '/settings-and-files/' | relative_url }}).

Keep `alamtalk-portable.txt` beside a portable executable. The installer creates
its own installation marker. Missing markers can make an installation
ineligible for unattended updates; use a complete package to establish the
correct identity.

An older installer without the signed updater needs one manual upgrade to
establish the trust root. Future published releases use the in-app installation
path. Updates use compressed full packages; differential patches are unsupported.

## What the Windows pipeline verifies

The signed release workflow exercises invalid-signature rejection, a real
portable upgrade, a real installer upgrade, and failed-start rollback. It
checks the installed executable's identity and byte-for-byte preservation of
synthetic session, archive, settings, and media fixtures. Successful upgrade
scenarios must render the updated application and acknowledge its startup.

These automated fixtures do not pair real WhatsApp accounts. Live linked-account
upgrade testing and device compatibility remain separate checks. If you need
help, use [Troubleshooting]({{ '/troubleshooting/' | relative_url }}) and include
the version and exact failure without sharing private account data.
