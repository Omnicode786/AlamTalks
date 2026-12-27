# Alam Talk version numbers

The first update in this series is **0.0.01**. Each subsequently delivered update
increments the patch number: **0.0.02**, **0.0.03**, through **0.0.99** and then
**0.0.100**. CI retries and fixes made before a candidate is delivered retain
that candidate's number.

Application UI, installer display, release title and Windows product information
use this numbering. Rust package versions and updater verification use the
equivalent canonical numeric form, such as `0.0.1`. The updater accepts padded
GitHub tags such as `v0.0.01` without modifying signed package identities.

For the next delivery update Cargo.toml and its package entry in Cargo.lock from
`0.0.1` to `0.0.2`. The displayed `0.0.02` is generated during compilation.
Update the documentation's version and publish tag `v0.0.02` after the checks.
The release workflow validates the correspondence and tests installation and
recovery before publishing its signed assets.
