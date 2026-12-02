# Third-party components — provisional inventory

This document is an inventory, not a complete third-party legal notice bundle.
The Rust and JavaScript dependency graphs are recorded in Cargo.lock and
pi/package-lock.json. Their licenses are independent of the project's dual
license. The exact license texts, copyright notices, and any upstream NOTICE
files must be collected and verified against the resolved versions before
public binary distribution.

## Key components

| Component | Source |
|---|---|
| vmix-rs and its workspace crates | https://github.com/MikanseiLaboratory/vmix-rs (pinned revision in Cargo.toml) |
| streamdeck-plugin and protocol/macros | https://crates.io/crates/streamdeck-plugin |
| @mikanseilaboratory/streamdeck-pi-client | https://www.npmjs.com/package/@mikanseilaboratory/streamdeck-pi-client |
| React / React DOM | https://github.com/facebook/react |
| Tokio | https://github.com/tokio-rs/tokio |
| serde / serde_json | https://github.com/serde-rs/serde |
| windows-sys | https://github.com/microsoft/windows-rs |

The upstream project's icon assets are retained; separate asset provenance and
any applicable terms should also be checked.

## Release checklist

- Resolve the actual Rust target dependency graph for each shipped platform.
- Identify JavaScript packages actually included in the built PI assets.
- Collect exact license texts and required notices from those versions.
- Verify attribution and asset rights; include the resulting notices in the package.
- Reinspect the final archive.

Status: incomplete. Do not treat this inventory as proof of redistribution compliance.
