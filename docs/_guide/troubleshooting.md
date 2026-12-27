---
title: Troubleshooting
description: Identify a build, investigate startup and update problems, and report issues without exposing private data.
nav_order: 5
---

## Start with the build identity

Open About and record the version and source revision. On Windows you can
also run this from the application's folder:

```powershell
.\AlamTalk.exe --build-info
```

This prints build metadata without opening a profile. Include it when
[reporting a problem](https://github.com/Omnicode786/alam-ki-chats/issues/new/choose),
along with your Windows version and steps to reproduce it.

## The application does not open

Extract the entire portable ZIP before starting `AlamTalk.exe`. Keep its
runtime DLLs and `alamtalk-portable.txt` beside the executable. Do not run the
program from inside the ZIP or copy only its executable to a new folder.

The interface needs OpenGL 2.0 or newer. If the startup error mentions
OpenGL or a graphics context, check your graphics driver. Virtual machines
and remote desktop environments can expose different graphics support from
the physical desktop. A passing headless layout test does not confirm that
the application can render in that environment.

Use the packaged installer if a portable copy is missing files. If startup
still fails, include the exact error and build identity in your report.

## Sending or forwarding is unavailable

Confirm that you are connected and that the conversation allows your account
to send. Admin-only groups and other restricted destinations can deliberately
disable the composer or refuse forwarding. Selecting a different account does
not grant access to another account's messages.

For a drag-and-drop problem, note whether it happens inside Alam Talk,
between its windows, or between Alam Talk and File Explorer. Include the item
type, selection count, and whether the media had already downloaded.

## An update is missing or did not install

Check **Settings > System** for update preferences and the manual check.
Only a newer published GitHub Release with matching signed packages is offered
as an update. A successful Actions build on its own is not a published update.
Existing installations keep their saved update preferences.

If the update is ready, choose **Restart to update** or quit the application.
Closing its window can leave it running in the tray. If installation or
startup fails, the helper attempts to restore the previous executable; report
the failure rather than repeatedly replacing profile files. Read the
[update guide]({{ '/automatic-updates/' | relative_url }}) for recovery limits.

## A media-heavy chat feels slow

Record the approximate number and type of visible attachments, window size,
display scaling, GPU and driver, and whether the files were cached. Compare
the same chat before and after changing one condition. If possible, reproduce
the problem with synthetic content rather than sharing a personal chat.

Report scrolling, decoding, transfer speed, and typing delays separately.
Network transfer time and rendered frame time measure different work. Large
uploads can also be limited by the connection or remote service.

## Preserve your profile while investigating

On Windows the default profile is `%LOCALAPPDATA%\AlamTalk`. Its account state,
configuration, and media cache are separate from the installed application.
Do not delete session databases or account keys to fix a rendering or update
problem. Unlinking an account is not a routine troubleshooting step.

An encrypted archive needs its original account key from the OS keyring.
Copying a database alone is not a complete backup. Do not copy databases
while the application is writing to them. Read
[settings and files]({{ '/settings-and-files/' | relative_url }}) before
planning a backup or recovery.

## Share diagnostics safely

Use **Settings > Files > Log > Open** to find the current log. The previous
run's log can help after a restart. Review it before sharing, and provide only
the relevant, redacted portion. Never upload databases, account keys, QR codes,
personal chat captures, or call audio/video dumps without everyone's consent.

If you cannot reproduce the problem yet, describe what you do know. A clear
report helps me investigate it without asking you to expose private data.
