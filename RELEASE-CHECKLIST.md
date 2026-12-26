# Alam Talk release gates

Windows packaging is manual and is held until implementation review is complete.
Keep the current build. Source formatting and focused model checks may run while
implementation continues. A passing compiler alone does not complete this list.

## Implementation review before the next Windows candidate

- [x] Independent display branding and Windows resource identity implemented.
- [x] Charcoal dark palette and muted green controls implemented.
- [x] Account-scoped detached conversation ownership implemented.
- [x] Selecting a detached contact docks its view and closes its native window.
- [x] Shared backend connections and scoped widget/clipboard state implemented.
- [x] Optional tabs, ordering, pinning and independent parked view state implemented.
- [x] Tab keyboard navigation implemented.
- [x] Draft checkpointing and startup hydration protection implemented.
- [x] Transactional migrations and encrypted recovery snapshots implemented.
- [x] Local conversation pins and native downloaded-file dragging implemented.
- [x] Dedicated call viewport over the existing calling engine implemented.
- [x] Animation texture bounds and reduced-resource pacing implemented.
- [ ] Complete split views with independent input, search, scrolling and composers.
- [ ] Complete tab detachment by dragging and docking targets.
- [ ] Complete compact-window controls and workspace restoration behavior.
- [ ] Dedicated local-pins grouping and drag reordering.
- [ ] Local message and attachment bookmarks and retrieval UI.
- [ ] Lazy outgoing attachment preparation and inter-conversation drag targets.
- [ ] Cache budgets and automatic cleanup protecting active and retained files.
- [ ] Complete search/productivity and configurable shortcut controls.
- [ ] Finish Windows appearance/accessibility integration and visual audit.
- [ ] Review all original brief requirements against implemented behavior.
- [ ] Review update/rollback behavior and attribution.
- [ ] Stamp revision and verify packaged-file identity; remove only stale project artifacts.

## Verification after the completed implementation candidate

- [ ] Formatting, full Windows test suite and Clippy pass.
- [ ] Fresh release binary and installer built from the reviewed revision.
- [ ] Installer, uninstaller, preservation and executable metadata checks pass.
- [ ] Packaged executable launched and visually inspected on the user's computer.
- [ ] Ten-window, focus, clipboard, DPI and monitor restoration checks pass.
- [ ] Native drag/drop, tabs, splits, offline recovery and storage checks pass.
- [ ] Actual startup, idle CPU/memory and frame-time measurements recorded.
- [ ] Authorized test-account pairing and incoming/outgoing voice/video checks recorded.
- [ ] Final installer and checksum delivered to Downloads with limitations documented.

Checked implementation boxes mean source exists, not verified production behavior.
Never call the old ZapFast baseline the finished Alam Talk application.
