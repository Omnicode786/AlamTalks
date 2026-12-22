---
title: AlamTalk desktop design
---

# AlamTalk desktop design

AlamTalk uses a compact navigation rail, resizable conversation list and a
conversation pane. The reference is the native Windows client documented in
2024. Observable behavior comes from
[WABetaInfo](https://wabetainfo.com/whatsapp-is-rolling-out-a-pop-out-chat-feature-for-windows-beta/)
and [Windows Latest](https://www.windowslatest.com/2024/05/04/whatsapp-on-windows-11-gets-a-new-adaptive-ui-multi-window-and-navigation-menu/).
These reports describe individual compact conversation windows and a narrow
layout that gives the conversation the available width.

The following ownership behavior is the user's explicit requirement. Detaching
a conversation moves its existing view into a separate chat-only window.
Selecting that contact in the main list returns it to the main pane and closes
its detached window. Draft text, staged attachments, selection and scrolling
belong to that conversation view. There is only one active view per account/chat
pair. Detaching must not instantiate a second messaging backend.

## Layout and controls

- Keep the existing 52-point navigation rail and a resizable list.
- Use the Windows system font, compact headers and restrained green accents.
- Keep native window controls so Windows Snap and keyboard controls work.
- A detached window contains the conversation and its controls.
- Pinning a window changes its native window level independently.
- Tabs and splits are optional view arrangements in the same workspace.
- All send and attachment actions retain an account and recipient.
- Menus expose capabilities only when an implemented operation is available.

## Motion and rendering

The existing glow renderer uses GPU-backed textures and geometry. Foreground
motion follows display refresh timing. Time-based transitions must settle without
blocking input. Inactive decorative work is paced down, and the reduced-resource
preference removes transition delays. Windows reduced-motion preferences are
queried without changing system settings.

GPU rendering and hardware video codecs are separate implementation concerns.
Hardware decoding, encoding and GPU memory consumption need their own evidence.
The presence of OpenGL does not establish that video processing is accelerated.

## Verification

Use synthetic conversations for screenshots and layout checks. Record frame
times, idle CPU, private memory and GPU activity on the same reference computer
before and after changes. Test at least ten detached conversations, monitor
disconnection, DPI changes, sleep/resume and account switching.

This specification describes the intended behavior. The detached renderer,
tabbed layout and split layout remain under development.
