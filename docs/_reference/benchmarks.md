---
title: Performance measurements
description: Historical Linux memory and startup measurements, plus synthetic Windows development benchmarks and their limits.
permalink: /benchmarks/
nav_order: 4
seo:
  title: "Memory and Startup: AlamTalk vs WhatsApp Web"
---

## Results

These are historical Linux baseline measurements from before the public
**0.0.01** version series. They are retained with their original method and
version labels for context. They are not measurements of the current Windows
installer and do not establish its memory use, startup time, or frame rate.

AlamTalk used **150 MB of idle RAM**, compared with **1.13 GB for WhatsApp Web
and its Chromium processes**. Both clients were linked to the same account.
These are medians from four paired runs on one Linux desktop, measured on
15 September 2026.

AlamTalk 0.16, with in-app video and image previews, animated stickers, and
more of the interface, uses about **200 MB** idle on the same desktop. The
table below is the measured 0.13.1 run.

| Measurement | AlamTalk 0.13.1 | WhatsApp Web + Chromium |
| --- | ---: | ---: |
| Idle RAM, PSS | **150.0 MB** / 143.1 MiB | **1,127.6 MB** / 1,075.4 MiB |
| Process start to first window | **152 ms** | **528 ms** |
| Chat UI observed, approximate* | **0.69 s** | **4.13 s** |

**The chat display took longer on the web.** The distinction between the two
timings matters: a browser window can appear while WhatsApp is still loading.
The first-window measurement uses the same compositor event for both apps.

*The chat-UI observations use different detectors: AlamTalk's generic “Chats”
header in a cropped screen capture, and WhatsApp Web's chat pane with at least
one row in the page. Both include detection and window-placement overhead.
They illustrate what we observed; they do not establish a precise multiplier
for time to a fully usable or synchronized conversation.*

[Download the memory chart](/assets/benchmarks/2026-09-15/memory.png) ·
[Download the startup chart](/assets/benchmarks/2026-09-15/startup.png)

## The four runs

Each RAM figure is the median of five idle samples. The headline figures are
the medians of these four runs. MB and GB use decimal units; MiB uses binary
units.

| Run | AlamTalk RAM, MiB PSS | Web + Chromium RAM, MiB PSS | AlamTalk first window | Chromium first window |
| --- | ---: | ---: | ---: | ---: |
| 1 | 147.9 | 1,093.1 | 156.0 ms | 526.2 ms |
| 2 | 143.1 | 1,071.8 | 154.1 ms | 516.9 ms |
| 3 | 143.1 | 1,057.3 | 150.3 ms | 548.6 ms |
| 4 | 129.4 | 1,078.9 | 150.8 ms | 529.6 ms |

[Download every sample as CSV](/assets/benchmarks/2026-09-15/measurements.csv)
or [JSON](/assets/benchmarks/2026-09-15/measurements.json).
All completed pairs are included. A fifth pair was interrupted before its
first memory sample and is excluded.

## How we measured

**Machine and software.** AMD Ryzen 5 7500F, 62.4 GiB usable RAM, Arch Linux
7.2.3, and Hyprland. AlamTalk was the installed 0.13.1 release, using real
linked chats. Chromium was version 152.0.7977.82, with a dedicated profile,
one WhatsApp Web page, and no installed extensions. The regular browser
profile remained open in the background.

**Launches.** Each tested application was fully stopped before launch. The
linked account, local data, and caches were retained. These were fresh
processes with warm OS caches, rather than starts after a reboot or reopening
from the tray. Application order alternated between pairs. A monotonic timer
started immediately before process creation; a Hyprland IPC listener recorded
the new window's `openwindow` event and checked its process ID.

**Idle state.** Each app showed its chat list in a foreground window sized
1280 × 800 logical pixels. After detecting the chat UI and waiting ten
seconds, we took five memory samples separated by a one-second sleep.

**RAM accounting.** We summed `Pss` from `/proc/PID/smaps_rollup` for the
application's processes. PSS assigns each process its proportional share of
shared pages, so summing it avoids counting those pages repeatedly.
The [Linux kernel documentation](https://www.kernel.org/doc/html/latest/filesystems/proc.html)
defines the metric. Chromium's total includes its browser, renderers, GPU,
utility, zygote, and crash-handler processes: 14 processes in these runs,
compared with one for AlamTalk. Neither app had swapped memory in the samples.

## What the comparison covers

- **One Linux machine and one account.** Local history and caches differ
  between clients. Memory use changes with workload and session length.
  These measurements do not cover macOS or Windows.
- **WhatsApp Web together with its dedicated browser.** We did not measure
  an empty-browser baseline. The numbers do not establish the incremental
  cost of adding a WhatsApp tab to an already-open browser. Shared pages with
  the existing browser profile affect PSS attribution.
- **Resident system RAM.** GPU VRAM and all operating-system or compositor
  overhead are not separately measured.
- **Window appearance and observed chat display.** These are distinct from
  completing message synchronization, connecting to WhatsApp, or sending a
  message. The two chat-UI detectors are not equivalent readiness tests.

The exported data contains only counts, timings, and memory measurements.
It contains no messages, contact names, credentials, QR codes, or screenshots
of private chats.

## Windows development measurements

The [baseline run](https://github.com/Omnicode786/alam-ki-chats/actions/runs/52013451206)
used revision `c5f0938`. The
[comparison run](https://github.com/Omnicode786/alam-ki-chats/actions/runs/52074465486)
used revision `d1d3458`. These are synthetic layout and file-processing
workloads from development, not measurements of WhatsApp transfer speed or
rendered GPU frame time. The runs used separate hosted Windows machines, so
filesystem and runner differences are part of the comparison.

| Workload | Baseline | Comparison |
| --- | ---: | ---: |
| Select 1,000 of 10,000 messages, median | 73.602–76.698 ms | 3.902–4.024 ms |
| Emoji picker scroll, p95 | 125.827 ms | 2.695 ms |
| Media chat scroll, median / p95 | 1.460 / 2.291 ms | 1.534 / 2.404 ms |
| 5,000-chat list scroll, median / p95 | 1.771 / 2.008 ms | 1.835 / 2.714 ms |
| Archive tick queries | 489.4–511.6 µs | 625.9–644.4 µs |

Selection and emoji workloads improved substantially. The other rows do not
show a general speedup: some tail latencies and query timings increased.
These results do not establish a particular frame rate, lower GPU use, or
faster network transfers. New performance reports should include the exact
revision, workload, hardware, cache state, and measurement method.

## Try Alam Talk

Use the [download guide]({{ '/download/' | relative_url }}) for current Windows
builds and source-build options. The
[feature support guide]({{ '/compatibility/' | relative_url }}) lists current
limits and verification coverage.
