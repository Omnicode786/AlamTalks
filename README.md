# Alam Talk

Real desktop messaging. Reimagined.

Alam Talk is an independent, unofficial WhatsApp-compatible desktop client.
Made with love by **Muzammil Alam**.
Required third-party attribution is retained in LICENSE and THIRD-PARTY-NOTICES.md.

Development is in progress. See IMPLEMENTATION.md for requirements and evidence.
The existence of an installer does not establish completion of the requested
multi-window, drag-and-drop, calling or performance acceptance tests.

## Windows installation

Download AlamTalk-Setup-x64.exe with the signed update manifest from the GitHub
Actions build. Verify the publisher signature and package checksum before running
the installer. Windows Authenticode signing is not configured.
The installer runs per user and preserves application data during uninstall.

## Privacy

No telemetry or hosted application backend is introduced.
Use dedicated authorized accounts for development. Protocol compatibility and
availability depend on WhatsApp and its unofficial client implementation.

## Licensing

See LICENSE and THIRD-PARTY-NOTICES.md. Alam Talk is not affiliated with WhatsApp
or Meta.

## Profile locations

Windows stores account data under `%LOCALAPPDATA%\AlamTalk`, separately from
cached attachments. The storage controls never clear authentication or chat history.
Use `AlamTalk.exe --data-dir D:\AlamTalkProfile` to create a separate profile on
another drive. Existing profiles stay in their original folders.

## Build identity and recovery

The installer includes `build-info.json`. `AlamTalk.exe --build-info` prints the
same product version and source revision without opening a profile. About shows
the revision so the application can be matched to its build.

Keep the previous installer before upgrading. Schema upgrades retain an encrypted
`archive.db.before-schema-1` snapshot and refuse newer incompatible data. A
snapshot needs its original account key in Windows Credential Manager. Keep that
key and the complete account folder together. Recovery should use a compatible
Alam Talk executable, with the application closed and the current data preserved.

The repository is private. Update checks are off by default. Manual release
access uses your signed-in GitHub browser. Publisher signing and public automatic
update distribution must be configured before relying on unattended updates.
