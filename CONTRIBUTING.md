# Contributing to Alam Talk

I'm **Muzammil Alam**, and I'm building Alam Talk in the open because I want
better desktop messaging to be something we can improve together. If you've
ever thought, "I wish this worked better," I'd like to hear from you.

You don't need a large feature or years of Rust experience to help. A clear bug
report, a tested fix, a translation, an accessibility improvement, or a guide
that saves someone time all matter. Thank you for taking the time to contribute.

## Find a way to help

| If you enjoy… | A useful contribution |
| --- | --- |
| Trying software | Test a build and report reproducible problems with the exact version and steps. |
| Making things feel right | Explain a keyboard, screen-reader, layout, or motion problem with an offline demo capture. |
| Writing and teaching | Improve an unclear guide, fix a broken link, or document a workflow you've checked. |
| Languages | Improve a translation and check it in context, including narrow windows and long labels. |
| Performance work | Record a baseline, isolate the bottleneck, and compare the same workload after your change. |
| Rust and desktop development | Pick a focused issue, discuss the approach, and send a tested change. |

Browse [issues](https://github.com/Omnicode786/alam-ki-chats/issues) or
[open an issue](https://github.com/Omnicode786/alam-ki-chats/issues/new/choose)
with the problem you want to work on. If it's your first contribution, say so
and describe what you'd like to learn or improve. Large changes should start
with a discussion so we can agree on the problem and avoid unnecessary work.

For toolchains, native dependencies, offline demos, and local checks, read
[Development](DEVELOPMENT.md). For everyday controls, read the
[user guide](https://omnicode786.github.io/alam-ki-chats/using-alamtalk/).

## Before opening an issue

Search open and closed issues first. For a bug, use the bug form and include
the exact steps to reproduce it. Include your OS, the version and revision from
About or `AlamTalk.exe --build-info`, what you expected, and what happened.
For drag-and-drop issues, name the source and destination applications and
whether the items were downloaded already. For performance issues, include the
workload and measurement method. Review any log before sharing it and remove
personal information. Never upload a complete profile or database.

If the report is missing something needed to reproduce it, I'll ask for the
details. A minimal example using offline demo content is especially helpful.

For a feature, explain the user problem. Discuss large changes in an issue
before writing code. Existing code does not guarantee that a feature fits the
project.

Product boundaries and upstream responsibilities:

- The protocol comes from [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust).
  A capability it does not support is fixed upstream first, not reimplemented
  here.
- AlamTalk will not embed a browser engine, add telemetry, or introduce a
  AlamTalk-operated service. Features that send message content to a third
  party are out of scope.
- AlamTalk will never automate WhatsApp: no bots, MCP server, or API,
  command-line or scripting interface that reads or sends messages, and no
  scheduled, bulk or automatic replies. WhatsApp's terms forbid automated
  use and it bans accounts for it.

The [feature support guide](docs/_reference/compatibility.md)
describe what is implemented today, not permanent exclusions. Missing features,
codec restrictions, and download limits do not by themselves make a report out
of scope. Check the relevant code and reported version when a guide and a
report disagree; leave uncertain product decisions to the maintainer.

Never post screenshots of real conversations, contact names, phone numbers,
keys, or QR codes. Crop a capture to the part that shows the problem and
redact everything personal in it.

Duplicate, out-of-scope, or incomplete issues may be closed with a short
explanation. A bug can be closed once its fix is on `main`, with the commit and
release status stated. Reopen the issue if it persists after updating.

## Design principles

1. **Native and fast.** Startup time, idle work, memory use, and binary size
   are product features. Keep the UI thread free of network and disk waits.
2. **Focused.** Prefer a complete, coherent workflow over a collection of
   settings, modes, and speculative features.
3. **Honest integrations.** Use whatsapp-rust for what it supports. Do not
   advertise a capability merely because a protobuf field exists for it.
4. **Cross-platform by default.** Linux, macOS, and Windows are supported
   products. Platform-specific code must be isolated and the other targets
   must keep compiling.
5. **Small dependency surface.** Reuse the standard library and existing
   crates where practical. A new dependency needs a concrete benefit worth its
   build time, binary size, maintenance, and security cost. Crates come from
   crates.io or from repositories under `github.com/crmne/`; never vendor
   dependency source or point a dependency at another fork. To fix a
   dependency, send the fix upstream and ask the maintainer to carry it in a
   crmne fork until a release includes it. The maintainer has explicitly
   approved pinned commits from the official `github.com/oxidezap/whatsapp-rust`
   repository once our carried fixes have merged upstream. CI fails on any
   other source.
6. **Private data.** The archive is personal data. Never log message contents,
   phone numbers, keys, or QR payloads.

## Pull requests

Keep each pull request to one change. A pull request that bundles unrelated
fixes or features will be closed with a request to split it. Explain why the
change belongs in AlamTalk, what changed, and how you tested it. Avoid unrelated
formatting, refactors, generated prose, and large mechanical rewrites.

`main` has a linear history. Outside pull requests are squash-merged into one
focused commit with contributor credit; merge commits are not accepted. A
maintainer may push fixes to your branch before merging it.

Understand the changes you submit and be ready to explain them during review.

Code changes should include tests for behaviour that can regress. User-visible
behaviour, settings, files, or network access must be documented in the same
pull request.

### Screenshots

Every pull request that changes what the app looks like needs before-and-after
screenshots or a short recording **in the pull request description**. Capture
them with the `demo` feature (`cargo run --features demo -- --demo`, or
`--demo-shot` for an automated window capture) so they show only synthetic content, and
include light and dark themes when colours or layout change. Do not commit
screenshots, recordings, comparison pages, or other review media to the
repository: CI fails on media under `docs/` that no page uses, and on images,
videos or HTML pages named like review evidence.

An interactive HTML comparison, with theme and size selectors and Before and
After buttons or a slider, helps with larger changes. Attach it to the pull
request as one self-contained `.html` file with the captures embedded, which
GitHub hands readers as a download to open in a browser, or publish it
elsewhere, for example with GitHub Pages from your fork, and link it from the
description. A gist does not work: GitHub shows its HTML as source.

### Checks

Run the same checks CI runs before submitting:

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo test --locked --all-targets --all-features
RUSTDOCFLAGS='-D warnings' cargo doc --locked --all-features --no-deps
```

Leave the translation template and catalogs (`alamtalk.pot` and the PO files)
out of pull requests that add or change UI strings: the maintainer regenerates
them on `main`, and regenerated catalogs bury the real change and conflict with
every other pull request. Keep each translatable literal inside its own
`gettext` call so extraction can find it. A pull request that is a translation
itself edits its PO file and passes `.github/scripts/update-translations.sh
--check`, using GNU gettext tools with Rust support. Normal Cargo builds compile
the catalogs without gettext tools.

Linux needs the development packages listed in
[Development](DEVELOPMENT.md#linux); `nix develop`
provides the complete development environment. When changing `Cargo.lock` or
`flake.nix`, also verify `nix build` on a Nix host or wait for the Nix CI job.
Passing CI is required, but does not replace review for correctness, product
fit, maintainability, or security.

[Development](DEVELOPMENT.md) maps the codebase and explains local checks.

By contributing, you agree that your contribution is licensed under the
project's MIT License.
