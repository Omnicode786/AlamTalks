# Alam Talk packaging

The verified Windows x64 release path is .github/workflows/release.yml.
Manual runs build and validate a candidate without publishing. Publishing a stable
GitHub Release builds its exact main-branch commit, signs the outputs, verifies
actual upgrade and rollback on Windows, then publishes the complete asset set.

To publish packages that already passed that entire workflow, run
`.github/workflows/publish-verified.yml` with the successful source run ID.
It checks the source jobs, main-branch ancestry, build identity, every package
hash, and the existing publisher signature. It uploads the exact packages to
a draft release before publishing it. No signing key is needed for this path.
The tag identifies the tested application's revision, not a later docs-only
commit. GitHub's workflow token publishes it without recursively launching a
second release build.

The application displays 0.0.01, followed by 0.0.02 and so on. Cargo uses canonical
0.0.1, 0.0.2 internally. Padded release tags such as v0.0.01 are supported. See
VERSIONING.md and packaging/UPDATE_SIGNING.md.

packaging/windows/package.ps1 produces AlamTalk-Setup-x64.exe,
AlamTalk-Portable-x64.zip, versioned updater packages, revision metadata and
checksums. Signing occurs after compilation in a separate job. The Inno installer
uses the stable Alam Talk AppId and %LOCALAPPDATA%/Programs/AlamTalk directory.
User data remains separately under %LOCALAPPDATA%/AlamTalk.

packaging/windows/smoke-test.ps1 verifies package identities, installed resources,
DLL hashes, startup and data-preserving uninstall. verify-updater.py additionally
checks publisher-signed downloads, kept staging, actual installer/portable
replacement and failed-start rollback using isolated fixtures.

Other packaging recipes are retained as source templates. They are not evidence
that Linux, macOS, ARM64, MSI, Winget, AUR, Homebrew or external package repositories
have been published or verified for this release. Do not advertise an external
package repository or run its installation commands without that verification.

Never delete a working installed build or the user's profile to package an update.
A candidate is complete only after strict checks, packaging, installer tests and
inspection of the actual downloaded executable.
