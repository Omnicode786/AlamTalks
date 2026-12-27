---
title: Building on Linux
description: Linux source builds, native prerequisites, and the current distribution status.
permalink: /whatsapp-on-linux/
nav_order: 6
alternates:
  - lang: en
    url: /whatsapp-on-linux/
  - lang: pt-BR
    url: /pt-br/
---

Alam Talk retains Linux support in its source. The current release pipeline
builds and verifies Windows x64; it does not publish verified Linux packages.

If you'd like to work on Linux support, start with the
[development guide](https://github.com/Omnicode786/alam-ki-chats/blob/main/DEVELOPMENT.md#linux).
It lists the compiler, audio, and window-system dependencies. Install Rust
through rustup so the checkout selects the pinned toolchain, then build with
the lockfile:

```sh
git clone https://github.com/Omnicode786/alam-ki-chats.git
cd alam-ki-chats
cargo build --locked --release
./target/release/alamtalk --build-info
```

Use `cargo run --locked --features demo -- --demo` for offline UI work. A real
window still needs a working display server and graphics driver. For desktop
launcher integration, the repository includes `packaging/install-user.sh`.
Review it before running it against your installation.

Package recipes in the source are not evidence that a public AUR, DEB, RPM,
Flatpak, or other repository is available for this release. Follow the
[download guide]({{ '/download/' | relative_url }}) for current distributions.

I'd welcome help testing Linux builds, keyboard navigation, desktop
notifications, audio devices, and window behavior. Include the distribution,
desktop environment, display server, and source revision in a report. See
[Build Alam Talk with me]({{ '/contributing/' | relative_url }}).
