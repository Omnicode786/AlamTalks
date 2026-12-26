# Packaged Windows acceptance record

Use only the freshly built executable matching build-info.json. Use --demo with
an isolated --data-dir for synthetic inspection. Never use personal archive rows
as test fixtures. Keep the existing Downloads build.

## Required observations

- Product metadata, build-info revision and executable SHA match the manifest.
- Installer contains the same executable and VC runtime; uninstall preserves data.
- Login, chat list, menus, settings, About, title bars, icon and shortcuts show Alam Talk.
- Deep charcoal default, dark green accents and Windows high-contrast behavior render correctly.
- Detach one chat; its composer, selection and scroll belong to its native view.
- Click the same contact in main: native view closes and its draft returns to main.
- Type distinct drafts in a two-pane split; focus, paste and send recipient stay independent.
- Reorder/pin/close tabs, detach by dragging, dock back, restore after restart.
- Compact and always-on-top controls preserve accessible call/chat controls.
- Drag a Unicode attachment to Explorer and to another conversation; no auto-send.
- Library and bookmark queries omit locked chats, paginate, and open the source message.
- Restore draft/workspace after interruption; cache cleanup preserves active/bookmarked files.
- Check ten windows, tray/background close, hotkey, monitor removal and mixed DPI.
- Record idle and active process samples using scripts/measure-desktop.ps1.
- Record frame-time and actual GPU measurements separately; CPU samples are not GPU proof.
- With the authorized paired account, verify incoming/outgoing voice/video and device changes.

A checkbox in RELEASE-CHECKLIST.md must remain open until that observation exists.
Do not describe a synthetic demo as real service interoperability or call quality evidence.
