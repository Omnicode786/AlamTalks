# AlamTalk implementation record

The baseline is upstream commit 010403fc964893f66a0ee3c8b28aa3360d9701ef.
Upstream remains https://github.com/Omnicode786/alam-ki-chats.
The original MIT license and dependency notices are retained.
Heavy compilation runs only on GitHub Actions.

## Acceptance gates

All items require evidence before completion is claimed.

- Reproducible baseline Windows build, lint and mock tests.
- Complete independent branding and per-user EXE installer.
- Independent chat windows sharing one backend per account.
- Window pinning, incoming and outgoing native file dragging.
- Tabs, splits and persistent workspace restoration.
- Authorized incoming and outgoing voice and video call tests.
- Search, offline recovery, media and storage controls.
- Measured desktop performance, accessibility and installer checks.

## Additional requirements

1. Upstream updates use a dedicated integration change, compare dependency
   revisions and retain focused regression tests. Never merge upstream release
   credentials, identifiers, update destinations or publishing jobs blindly.
2. Database migrations must be transactional and versioned. Before a migration,
   checkpoint SQLite and create a consistent backup. Never copy an active database
   without its WAL or mix account keys. Test fixtures only.
3. Persist recoverable drafts and workspace metadata atomically. Recovery must
   never submit drafts automatically.
4. Provide a reduced-resource preset controlling animation and media work while
   preserving message delivery, notifications and active calls.
5. Rollback requires a matching executable and compatible data snapshot. Preserve
   old installers. Refuse opening a newer incompatible schema with an older build.

## Verification scope

Source implementation and device verification are tracked separately in
RELEASE-CHECKLIST.md and FEATURE-COMPATIBILITY.md. Full Windows checks must pass
before a candidate is delivered. Live pairing, calling and performance measurements
remain required before production-readiness can be claimed.

## Conversation ownership

A chat detaches into one chat-only window. There is at most one live view for
an account/chat pair. Selecting that contact in the main list closes the detached
window and returns its draft, attachments and scroll position to the main pane.
The backend, database and account connection remain shared.

## Baseline history

The development root records the exact upstream revision. Upstream history
remains accessible through the upstream remote. The initial development commit
is a source snapshot to limit local history transfer. Original copyright and
MIT attribution are retained.

## GPU and motion requirements

The egui/eframe glow renderer is GPU accelerated. Hardware video codecs have
not been integrated or verified. Foreground decorative motion follows normal
refresh scheduling. Inactive windows and the reduced-resource preference pace
decorative updates. Animated content and live call media require separate
profiling. Improvements must be measured on a real desktop before claiming
lower compute use or smoother frame delivery.

## Release status

All Actions artifacts produced before completion of the acceptance gates are
development builds. They are not the final deliverable and must not be presented
as production-ready or placed in Downloads under a final-release claim.

## Implemented development changes

- Private repository and pinned Windows build Actions.
- AlamTalk UI text, application icon and translated brand strings.
- Windows data rooted under the user's local AlamTalk folder.
- Per-user installer and portable package recipe, with runtime files.
- Runner installer/uninstaller test preserving a synthetic data fixture.
- Reduced-resource preference and inactive decorative frame pacing.
- Periodic draft checkpoint scheduling through the existing encrypted archive.
- Conversation ownership and window-placement model with focused tests.

Detached native views, optional tabs, two independent resizable split panes,
compact modes, native outgoing file dragging, local pins and bookmarks, attachment
library, configurable shortcuts, command palette, cache budgets and workspace
restoration now have source implementations. They require the application and
packaged-executable verification gates in RELEASE-CHECKLIST.md.

## Migration and recovery changes awaiting verification

Archive schema changes now run in one savepoint and mark their schema version.
A database from a newer schema is refused before migration. An existing older
encrypted archive receives one verified encrypted snapshot before upgrading.
Fresh databases and databases already on the current schema make no snapshot.
Snapshots are retained as archive.db.before-schema-1 and require the account's
existing keyring key. Ordinary media cleanup must never include these files.

This supports data-preserving upgrades and deliberate rollback. Rollback uses retained installers and the matching encrypted snapshot; the existing
account key is required. This first independent release has no earlier compatible
Alam Talk installer. Automatic signed updates are disabled until a publisher is configured.

The dependency advisory audit passed on Actions run 51162116293.
This covers known advisories in the locked dependency graph and is not a
complete application security audit.

The isolated model harness reuses a lockfile seeded from the application so
it can resolve the exact pinned Serde release even after that release was
yanked from new dependency resolution. The full application continues to use
its original locked dependency graph.

## Verified focused checks

Actions run 51164570927 passed eight model tests, including conversation
ownership, account isolation, persistent workspace JSON, previous-layout recovery,
local pins and draft scheduling. Its source-format step produced a patch, which
was applied afterward. The Windows application tests remain in progress.

## Animation changes awaiting application tests

Animation previews now bound both axes, avoid an intermediate RGBA clone and
account for resident texture bytes when trimming inactive entries. Visible
playback is protected from eviction. These changes do not establish a measured
frame-rate or power improvement.

## Build naming

The Rust package and executable target are alamtalk. Packaging writes the
user-facing executable as AlamTalk.exe and uses the same name in shortcuts,
installer metadata, notifications and UI.
