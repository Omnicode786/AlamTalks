# Performance and interaction update

Preserve the accepted Alam Talk UI, authentication, native external file drag
and drop, account isolation, privacy rules and all existing features.

## Measurement

Baseline application code: a1aaf20. Measurement-only revision: c5f0938.
Baseline release measurements: Windows Actions run 52013451206 (completed).
The existing demo performance harness now measures Windows thread CPU time and
reports wall-clock p95/max as well as median. It uses synthetic archives and
messages only. Headless CPU layout/tessellation measurements do not establish
GPU frame time or WhatsApp network throughput.

## Implementation recorded, verification pending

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

## Current candidate

The user-facing version is 0.0.01 (canonical package 0.0.1). All requested code
paths are now present, with source review and full validation required before
starting release packaging. No new candidate installer has been produced yet.

Changes include bounded GPU texture uploads, asynchronous production emoji
rasterization, fair outgoing text priority, shorter sync work turns, sequential
transfer write tracking, verified cache reuse and bounded bulk preparation/copy
work. Native reference forwarding, account-scoped drag state, cross-window
pointer tracking, hover targets, previews and cancellation are integrated.
Selection/bulk actions extend to shared media and the attachment library.
Windows inline notification replies recheck account permissions and locks.
Double-click reply includes message text; common bubble layout uses 5-point gaps.
Origin-aware drag and viewer animations respect reduced motion. Signed in-app
updates, release signing, upgrade and rollback verification are integrated.

The complete tree and library are rebranded, guarded by a CI identity check.
Session directories and the com.alamtalk.desktop keyring service are retained.
Native behavior and actual packaged performance still require verification.

Baseline wall-clock results: bulk selection 1,000 of 10,000 rows had median
73.602-76.698 ms; emoji-picker scroll had p95 125.827 ms and max 219.341 ms.
Heavy-media scroll median was 1.460 ms, p95 2.291 ms; 5,000-chat scroll median
1.771 ms, p95 2.008 ms. These are synthetic CPU layout/tessellation measurements,
not GPU presentation or WhatsApp transfer throughput measurements.

## Measured candidate results

Release benchmark run 52074465486 completed successfully on source d1d3458.
Baseline run 52013451206 used source c5f0938. These are separate hosted Windows
machines, so small differences include runner and filesystem variance.

| Synthetic workload | Baseline | Candidate |
| --- | --- | --- |
| Select 1,000 of 10,000 messages, median | 73.602–76.698 ms | 3.902–4.024 ms |
| Emoji picker scroll, p95 | 125.827 ms | 2.695 ms |
| Emoji picker scroll, maximum | 219.341 ms | 3.448 ms |
| Media chat scroll, median / p95 | 1.460 / 2.291 ms | 1.534 / 2.404 ms |
| 5,000-chat list scroll, median / p95 | 1.771 / 2.008 ms | 1.835 / 2.714 ms |
| Long text chat scroll, median / p95 | 2.406 / 2.933 ms | 2.147 / 3.140 ms |
| Archive tick queries | 489.4–511.6 µs | 625.9–644.4 µs |

The major selection and emoji stalls improved substantially. The remaining
measurements do not demonstrate an across-the-board improvement: archive query
time was higher on this runner and some tail latencies also increased. No claim
of faster database queries, zero CPU usage, GPU frame rate or WhatsApp transfer
throughput follows from this harness.

The same-run 64 MiB file-sink comparison reduced seeks from 16,384 to one.
Three legacy runs took 1205.527 / 631.634 / 588.571 ms; the tracked-position
implementation took 598.873 / 642.716 / 507.955 ms. This confirms eliminated
seek overhead while also showing filesystem noise; it is not a network-speed test.

Cold first attachment to the UI took 2488.51 ms; subsequent attachments took
0.18–0.24 ms. The first UI frame took 189.73 ms cold and 50.46–52.85 ms warm,
with following frames around 1.6–2.3 ms. Cold startup remains a measured cost.
Windows thread CPU timer granularity is 15.625 ms, so zero median readings must
not be interpreted as zero computation. A latest-source photo-heavy scroll and
cache-retention run is included in the benchmark workflow before delivery.
