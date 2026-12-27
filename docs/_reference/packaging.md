---
title: Release packaging
description: How Windows installers, signed updates, and upgrade checks are produced.
nav_order: 20
---

The current verified distribution is Windows x64. Its
[release workflow](https://github.com/Omnicode786/alam-ki-chats/blob/main/.github/workflows/release.yml)
builds the application, packages it, signs the update checksums, and tests
installation and recovery. A manual workflow run creates a candidate without
publishing a release.

## Windows packages

The packaging script produces `AlamTalk-Setup-x64.exe`,
`AlamTalk-Portable-x64.zip`, versioned updater packages, `build-info.json`, and
checksums. The installer uses a stable AppId and installs per user under
`%LOCALAPPDATA%\Programs\AlamTalk`. The profile stays separately under
`%LOCALAPPDATA%\AlamTalk`.

The app displays **0.0.01** while Cargo uses `0.0.1`. Each subsequent delivered
application update increments that patch number. Read
[Versioning](https://github.com/Omnicode786/alam-ki-chats/blob/main/VERSIONING.md)
before preparing a release.

## Signing and verification

Signing happens after compilation. The updater checks the publisher signature
on the checksum manifest and the downloaded package's digest. Real-package
tests cover signature rejection, portable and installer upgrades, first-window
startup, failed-start rollback, and unchanged synthetic profile fixtures.

The signing key is a repository secret and must never be committed. Signing
setup is described in
[Update signing](https://github.com/Omnicode786/alam-ki-chats/blob/main/packaging/UPDATE_SIGNING.md).
Windows Authenticode signing is separate and is not currently configured.

Publishing a stable GitHub Release runs the verification pipeline before
attaching the complete signed asset set. A candidate in Actions is not offered
to existing installations until a newer signed release is published.

## Other platforms

Linux and macOS recipes are retained for development. They do not establish
that public packages, repositories, or signed application bundles have been
published for this version. Platform builds and device tests need their own
evidence.

For script locations and maintainer details, read
[Packaging](https://github.com/Omnicode786/alam-ki-chats/blob/main/PACKAGING.md).
