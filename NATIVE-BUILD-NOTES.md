# Native codec linker diagnostics

The locked dependency is openh264-sys2 0.9.9. Its source archive includes three
separate dct.asm units under common/x86, decoder/core/x86 and encoder/core/x86.
Its build script compiles separate native libraries and adds the NASM objects
without assigning globally unique member basenames. Rust combines these native
libraries into one rlib, so MSVC reports LNK4255 for duplicate dct.o member names.
The diagnostic says the affected object is linked without debug information.

No warning suppression, assembly disabling, binary stripping or codec replacement
has been added. Disabling NASM would remove optimized transforms and could regress
call/video CPU use; rewriting the third-party archive or vendoring a modified codec
would violate the project's pinned dependency integration policy. A safe permanent
fix belongs in the upstream native object naming/build integration. The codec's
existing decode/encode tests remain in the full Windows suite. The native debug-info
warning may remain visible; strict application Clippy checks are restored unchanged.

Sources inspected: the crates.io source archive for openh264-sys2 0.9.9 and its
build.rs; https://github.com/ralfbiedert/openh264-rs/tree/master/openh264-sys2.
The existing Windows OpenSSL LNK4099 missing-PDB messages also concern dependency
debug information. No cryptographic implementation was changed.
