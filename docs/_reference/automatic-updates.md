---
title: Automatic updates
---

Alam Talk checks GitHub Releases at startup and once a day while running.
New installations download signed updates automatically in the background.
Settings retains choices made in an earlier version. Under System, enable
Check for updates and Download updates automatically to use this behavior.
The installed version and Check for updates now are available in Settings.

An update banner shows progress, then Restart to update. You can continue chatting:
the downloaded update also installs when you Quit or next start the app. Closing
the window while background mode is enabled keeps the process running in the tray.
The updater does not restart an active conversation on a timer.

The installation identity and folder stay the same. Linked account databases,
OS keyring entries, settings, conversations and media remain in the existing
profile. If installation or startup fails, the helper restores the previous
executable. Automatic retries pause after recovery; check Settings for a fix.

An older installer without the signed updater needs one manual upgrade to
establish the trust root. Future published releases use the in-app installation
path. Updates use compressed full packages; differential patches are unsupported.
