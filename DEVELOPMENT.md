# Developing Alam Talk

I'm Muzammil Alam. If you're here to understand the code or contribute a fix,
thank you. This guide gets you from a checkout to a local build and explains
how to test without exposing anyone's conversations.

Read [Contributing](CONTRIBUTING.md) for review expectations and project
boundaries.

## Get the source

```sh
git clone https://github.com/Omnicode786/alam-ki-chats.git
cd alam-ki-chats
```

Install [Rust through rustup](https://rustup.rs/). The repository pins
**Rust 1.98.0**, Clippy, and rustfmt in `rust-toolchain.toml`; rustup selects
that toolchain inside the checkout. Keep `Cargo.lock` and use `--locked` so
your build uses the dependency versions checked by CI.

## Native build prerequisites

### Windows

Use Windows x64 with:

- Visual Studio Build Tools and the **Desktop development with C++** workload,
  including an MSVC compiler and Windows SDK.
- The Rust MSVC target, CMake, Strawberry Perl, NASM, and LLVM/libclang
  available to your developer shell. Native dependencies use these tools for
  compilation, assembly, and generated bindings.
- Git and a graphics driver providing OpenGL 2.0 or newer for running the UI.

The audio/video dependencies compile native code, so a Rust compiler alone is
not enough. If CMake cannot find a C/C++ compiler, open the Visual Studio x64
developer shell and confirm the C++ workload is installed.

```powershell
cargo build --locked --release
.\target\release\alamtalk.exe --build-info
```

A source build does not install shortcuts or register the app like the
Windows installer does. The Windows workflow is the reference for release
compilation, runtime DLL collection, Inno Setup packaging, and installer tests.
See [Packaging](PACKAGING.md).

### Linux

Install a C/C++ toolchain, CMake, Perl, clang/libclang, and the audio and window
system development libraries. For Debian 13 or Ubuntu 24.04 and newer:

```sh
sudo apt install build-essential cmake perl clang libclang-dev libasound2-dev libpipewire-0.3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev
```

On Arch Linux:

```sh
sudo pacman -S --needed base-devel alsa-lib pipewire clang libxkbcommon wayland cmake perl
```

With Nix, `nix develop` supplies the development environment. Use `nix build`
to verify changes that affect `Cargo.lock` or `flake.nix` on a Nix host.

```sh
cargo build --locked --release
./target/release/alamtalk --build-info
```

For Linux desktop integration, `packaging/install-user.sh` installs a built
release under `~/.local`, or the prefix you provide. Inspect its options before
using it. A normal `cargo run` does not need installation.

### macOS

Install Xcode Command Line Tools, the pinned Rust toolchain, CMake, and Perl.
The source retains macOS support and packaging templates. The current Windows
release workflow does not verify a macOS bundle; report macOS compilation and
device testing separately when contributing platform changes.

## Start with the offline demo

Use synthetic content for UI development, screenshots, and bug reproduction:

```sh
cargo run --locked --features demo -- --demo
```

To save a demo window to a PNG and exit:

```sh
cargo run --locked --features demo -- --demo-shot demo.png --demo-shot-delay 1500
```

This capture launches a real window and needs a working graphics context.
Headless layout tests do not prove that a packaged app can render. Hosted
Windows upgrade tests install Mesa only on their runner to provide the OpenGL
support needed for real-window verification.

Do not commit review captures. Attach them to the issue or pull request. Use
only the offline demo or dedicated authorized test accounts, never a personal
profile, real chat screenshots, session databases, account keys, or QR codes.

## Find the relevant code

| Area | Start here |
| --- | --- |
| Startup, CLI, native window | `src/main.rs` |
| Application state and event handling | `src/app.rs` |
| Conversation ownership and detached windows | `src/app/conversation_windows.rs` |
| UI components and settings | `src/ui/` |
| Offline samples and layout regressions | `src/demo.rs` |
| Profile locations and migrations | `src/paths.rs` |
| Update configuration and background service | `src/updates.rs`, `src/updates/` |
| Updater command-line integration | `tests/update_flags.rs` |
| Real signed upgrade and rollback tests | `examples/updater_smoke.rs`, `packaging/windows/verify-updater.py` |
| Website and user documentation | `docs/` |

The protocol implementation comes from `whatsapp-rust`. Keep protocol fixes
upstream rather than introducing a second implementation in this repository.

## Run the checks

Start with a focused regression test while working. Before submitting code,
run both default-feature and all-feature checks:

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo test --locked --all-targets --all-features
```

For documentation on Linux or macOS:

```sh
RUSTDOCFLAGS='-D warnings' cargo doc --locked --all-features --no-deps
```

In PowerShell, set the environment variable first:

```powershell
$env:RUSTDOCFLAGS = '-D warnings'
cargo doc --locked --all-features --no-deps
```

Do not remove `-D warnings`, add broad lint exceptions, or mark failing tests
as optional to make CI green. Record what you ran, the platform, and any checks
you could not run.

## Website and documentation changes

The site uses Jekyll. With Ruby, Bundler, and Node.js installed:

```sh
npm ci --prefix docs --no-audit --no-fund
cd docs
bundle install
bundle exec jekyll build --trace
```

The website workflow copies pinned motion assets and their license notices
into the generated site after Jekyll builds it. Follow
[the workflow](.github/workflows/website.yml) for a complete deployable build.
Use Jekyll's `relative_url` filter for site links so they work under the
repository's GitHub Pages subpath. Avoid changing the landing page's layout
or animations when correcting guide text.

## Performance and release evidence

Measure the same workload before and after a performance change. Record the
OS, hardware, build revision, dataset size, cache state, and measurement tool.
Separate layout timings from rendered frame times and end-to-end media or
network timings. Don't turn a result from one machine into a universal claim.

The [feature support guide](docs/_reference/compatibility.md) explains the
difference between implemented features, automated checks, and real-account or
device verification.
Outside contributors should open focused pull requests. Describe the problem,
the resulting behavior, and the evidence that supports the change.
