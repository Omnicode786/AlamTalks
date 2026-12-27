# Alam Talk feature compatibility

This is a source review, not a claim that live service or device tests have passed.
The full Windows test and packaging gates remain mandatory.

| Feature | Source status | Verification or limitation |
| --- | --- | --- |
| Independent branding, icon, executable, installer | Implemented | Verify actual packaged metadata and launch |
| Charcoal theme, Windows accent/high contrast, reduced motion | Implemented | Visual/accessibility device audit pending |
| GPU interface rendering | Existing glow/OpenGL renderer | Driver and frame-time measurements pending |
| Hardware video encoding/decoding | Not implemented | Current H.264 path uses software OpenH264 |
| One shared backend per account; detached chat ownership and docking | Implemented | Native focus, clipboard and ten-window tests pending |
| Optional reorderable/pinned tabs; drag detach/dock | Implemented | Native pointer capture/interoperability pending |
| Two resizable independent split panes; horizontal/vertical | Implemented | Full keyboard, clipboard and restored-layout checks pending |
| Compact conversation and call windows; always on top | Implemented | Windows sizing checks pending |
| Local unlimited ordered pins; server pins | Implemented / preserved | Local pins never modify WhatsApp pins |
| Local bookmarks, attachment library, saved searches, command palette | Implemented | Locked chats excluded from shared retrieval |
| Configurable shortcuts and optional global activation | Implemented | Windows registration can be rejected if already occupied |
| Incoming file drops and native outgoing file drag | Implemented | Virtual Outlook-only attachments and shell interoperability unverified |
| Cache budgets and media download preferences | Implemented | Soft budget preserves open/retained media; not an archive quota |
| Text, replies, edits, reactions, receipts, groups, polls, contacts, locations | Existing backend preserved | Real-account compatibility not yet retested |
| Multi-account, encrypted history, offline access, search | Existing backend preserved | No private archive contents used in synthetic tests |
| Voice/video incoming/outgoing; accept/decline; device switching | Existing protocol engine preserved | Authorized paired-account live tests required |
| Echo cancellation, microphone mute, speaker mute, camera toggle | Existing engine preserved | Actual device quality unverified |
| Group calls and call links | Existing engine paths preserved | Service capability and live tests required |
| Voice-to-video | Existing direct-call path | Group voice-to-video refused by underlying library |
| Per-call volume | Implemented in the speaker context menu | Attenuates call samples only; retains device switching and mute |
| Screen sharing | Not implemented | No supported capture/transport integration advertised |
| Call waiting | Not verified | Do not advertise reliable simultaneous-call support |
| Image/video/audio viewers, waveform, speed, document handling | Existing UI preserved | Format/device compatibility varies |
| Draft checkpoints, versioned migration, encrypted snapshot, workspace backup | Implemented | Account key required; newer incompatible schema refused |
| Signed unattended updates | Implemented; startup/periodic checks and automatic downloads enabled by default | Publisher key provisioned; actual signed package upgrade/recovery verification required before delivery |
| Update rollback | Helper backup, first-frame receipt and failed-start recovery implemented | Synthetic real-package upgrade and rollback smoke tests required; live linked-account upgrade not yet tested |
| Internal reference drag and forwarding | Implemented for individual and selected items across chats/windows | Account, lock and send-permission checks; native Shell dragging retained |
| Shared-media selection and bulk actions | Implemented | Bounded copies, non-overwriting filenames, aggregate/item progress and cancellation; native inspection pending |
| Image-heavy chat performance | Bounded background decoding and GPU texture upload pacing | Synthetic measurements recorded in PERFORMANCE-UPDATE.md; hardware presentation measurements pending |
| Notification inline reply and double-click reply | Implemented through existing manual send/reply paths | Windows toast and packaged interaction inspection pending |
| Origin-aware motion and bubble spacing | Implemented; reduced motion respected | Packaged geometry and accessibility verification pending |
| Update numbering | Display 0.0.01; canonical package 0.0.1 | Increment the patch number for each subsequent delivered update |

All user-facing controls must be tested in the packaged candidate. Unsupported or
unverified features are not included in a claim of complete production support.
