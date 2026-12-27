# Alam Talk signed updates

The embedded public key in assets/update-public-key.hex is the update trust
root. The established fastframe-update engine checks checksums.txt.sig before
accepting a release package. Missing or invalid signatures fail closed. The
production app has no runtime key or feed override.

ALAMTALK_UPDATE_SIGNING_KEY is an Actions repository secret, used only by the
separate signing job after compilation, checks and packaging. Build and pull
request jobs never receive it. The pinned native-packages action signs and
verifies the manifest without a plaintext private-key file. A DPAPI-encrypted
recovery backup is stored outside the checkout on the publisher's computer.
Never print, commit or upload an unencrypted private key.

Publishing a stable GitHub Release triggers .github/workflows/release.yml.
The tag must match Cargo's version, and the commit must belong to main. The
workflow builds that commit, signs packages, tests actual signed updates on
Windows, then publishes after upgrade and recovery checks pass. A manual run
verifies a candidate without publishing. No release approval environment was
configured in this repository when this pipeline was integrated.

The public installer and portable filenames remain AlamTalk-Setup-x64.exe and
AlamTalk-Portable-x64.zip. Versioned updater packages, updates.json,
checksums.txt and checksums.txt.sig accompany them. The portable updater ZIP
contains the versioned root folder the engine expects. Installation markers,
AppId, installation folder and the separate user profile remain stable.

New settings enable daily startup/background checks and silent downloads.
Existing update preferences are preserved. A verified staged package installs
on Quit or next launch, without restarting an active conversation on a timer.
A first-frame receipt precedes account migrations. Failure restores the prior
executable and pauses automatic retries to avoid a recovery loop.

The initial signature-enforcing version requires one trusted installer upgrade.
Old clients without its trust root cannot securely acquire that trust just from
unsigned metadata. Updates use compressed complete packages. Windows delta
patching and unsupported HTTP range resumption are not advertised.

packaging/windows/verify-updater.py checks corrupted-signature rejection,
kept-download verification, real portable and installer payloads, first-frame
acknowledgement and failed-start rollback. Its old-version receiver and profile
fixtures are synthetic and are never shipped. Byte-preserved synthetic session
files do not establish that a live WhatsApp account was tested.

Retain a separately protected key backup. Rotate through an old-key-authorized
bridge version that also trusts the next key. Update signatures are independent
of Windows Authenticode and SmartScreen reputation.
