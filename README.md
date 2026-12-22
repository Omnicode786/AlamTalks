# AlamTalk

Real desktop messaging. Reimagined.

AlamTalk is an independent, unofficial WhatsApp-compatible desktop client.
It builds on [ZapFast](https://github.com/crmne/zapfast) by Carmine Paolino,
using Rust, egui and whatsapp-rust. Original MIT attribution is retained.

Development is in progress. See IMPLEMENTATION.md for requirements and evidence.
The existence of an installer does not establish completion of the requested
multi-window, drag-and-drop, calling or performance acceptance tests.

## Windows installation

Download AlamTalk-Setup-x64.exe and its SHA-256 checksum from the private Actions
build. Verify the checksum before running the installer. Builds are unsigned.
The installer runs per user and preserves application data during uninstall.

## Privacy

No telemetry or hosted application backend is introduced.
Use dedicated authorized accounts for development. Protocol compatibility and
availability depend on WhatsApp and its unofficial client implementation.

## Licensing

See LICENSE and THIRD-PARTY-NOTICES.md. AlamTalk is not affiliated with WhatsApp
or Meta.
