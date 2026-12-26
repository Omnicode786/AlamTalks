# Performance and interaction update

Preserve the accepted Alam Talk UI, authentication, native external file drag
and drop, account isolation, privacy rules and all existing features.

## Measurement

Baseline application code: a1aaf20. Measurement-only revision: c5f0938.
Baseline release measurements: Windows Actions run 52013451206 (in progress).
The existing demo performance harness now measures Windows thread CPU time and
reports wall-clock p95/max as well as median. It uses synthetic archives and
messages only. Headless CPU layout/tessellation measurements do not establish
GPU frame time or WhatsApp network throughput.

## Required implementation and verification

- [ ] Measure baseline, identify dominant costs, repeat the same release benchmarks after changes.
- [ ] Prioritize interactive outgoing work without reordering privacy, session or shutdown barriers.
- [ ] Keep pending-message display immediate and delivery/failure transitions accurate.
- [ ] Internal drag of single and selected messages/media using original forward references.
- [ ] Account-safe, permission-safe targets, hover opening, preview/count, edge scrolling and cancellation.
- [ ] Preserve native external drags and drops and support transitions between native windows.
- [ ] Ctrl/Shift selection, Select All, bulk forward/copy/download/drag in conversations and shared media.
- [ ] Destination folder, non-overwriting filenames, item/aggregate transfer progress and cancellation.
- [ ] Bounded, non-blocking transfers, cache reuse, safe retries and resumability only where supported.
- [ ] Keep restricted group/channel permissions current and enforce again in the backend.
- [ ] Reduce image/document-heavy chat latency: decode queues, texture upload, layout, caching and GPU rendering.
- [ ] Origin-aware motion with interruption and Windows reduced-motion/high-contrast handling.
- [ ] Inline Windows notification reply through the existing account/send path with lock and permission checks.
- [ ] Double-click a message to reply; consistent 5 px bubble gaps and 10 px sender/run gaps without layout shifts.
- [ ] Genuine signed in-app updates from GitHub Releases, background download, restart/idle installation, rollback, stable identity and data-preserving upgrade tests.
- [ ] Test failures, interrupted operations, duplicate drops, large histories and concurrent transfers.
- [ ] Strict formatting, Clippy, complete suite, fresh production packaging and packaged native inspection.

## Existing behavior to retain

The renderer already uses glow/OpenGL. Image decoding uses bounded background
workers, image-cache eviction and scaled URI variants. Text sends already store
pending rows and submit asynchronously. Media downloads stream and verify data,
use cache paths and request refreshed references when necessary. Both UI and
backend enforce current conversation permissions. These are starting points for
measurement and targeted improvements, not reasons to replace working systems.

The CI repair build a1aaf20 passed all gates and is downloaded under
Downloads/AlamTalk-Verified-a1aaf20. The earlier e7f63d6 candidate exposed a native
geometry context-lock deadlock and is labelled runtime-issue. Do not deliver it.
The a1aaf20 demo is currently being used by the user; avoid interfering with it.
