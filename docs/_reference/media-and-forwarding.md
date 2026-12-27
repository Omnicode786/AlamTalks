---
title: Selecting, forwarding and saving media
---

Double-click a message to reply. Consecutive bubbles have a five-point gap and
sender changes have extra separation, including media and emoji-only messages.

Ctrl-click toggles selection and Shift-click extends a range. Select all selects
the items loaded in the current conversation or shared-media list. The attachment
library and shared media panes offer selection, forwarding, copying and bulk
downloads. Copy files requires downloaded attachments; ordinary conversation Copy
continues to copy message text. Windows copying uses the native file clipboard.

Drag one attachment or the selected items onto another conversation to forward.
Text messages have a drag handle beside the bubble, preserving text selection.
Hover over a valid contact or group to open it without ending the gesture.
The preview shows a thumbnail or icon and item count. Lists scroll at their edges.
Forwarding uses existing message references. Invalid, blocked, locked and read-only
destinations are rejected, with permissions checked again before sending.

Downloaded files continue to drag to Explorer through Windows Shell. Internal
gestures remain account-scoped between panes and detached conversation windows.
Only one destination can accept a gesture; replayed drops are ignored.

Bulk Download opens a destination folder picker. Existing names get a numeric
suffix instead of being overwritten. Transfers shows per-item status, bytes,
speed and overall progress. Cancellation removes unfinished temporary copies.
Network downloads and folder copies have separate concurrency limits and run
away from the drawing thread. Cached files are reused. The protocol library
manages supported retries and refreshed references; unsupported range resumption
is not simulated. Large selections are prepared in small worker turns.

Windows notifications for writable conversations include a manual reply field
while Alam Talk is running, including in its tray. Replies stay bound to their
account and conversation. If a chat becomes restricted, its unsent reply is kept
for review in the app. Locked conversations never send through an old notification.
