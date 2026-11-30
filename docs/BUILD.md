# Build and distribution

## Prerequisites

Install Rust via rustup, Git, Node.js/npm, and the native toolchain for the target. On Windows, install the MSVC C++ build tools. The workspace pins vmix-rs to a Git revision in Cargo.toml.

For packaging, install Elgato CLI:

```powershell
npm install -g @elgato/cli
streamdeck -version
```

CLI 1.10.5 was used in the reported Windows packaging check.

## Windows

Run from the repository root on the intended development branch.

| Command | Behavior |
|---|---|
| `.\update.ps1` | Pull current branch, test workspace, regenerate contracts, build and install locally |
| `.\update.ps1 -NoPull` | Same local update without git pull |
| `.\publish.ps1` | Generate contracts, build PI and Windows Release executable |
| `.\publish.ps1 -Pack` | Build and package for Windows |
| `.\publish.ps1 -PackOnly` | Package existing build outputs, without recompiling |

```powershell
git pull --ff-only
.\publish.ps1 -Pack
Get-ChildItem .\artifacts\plugin\*.streamDeckPlugin
explorer .\artifacts\plugin
```

Expected output: `artifacts/plugin/com.m4rshal.vmix.streamDeckPlugin`. Open it to install. Clean-install QA remains pending.

The packer stages a temporary copy, sets CodePath to bin/plugin.exe, removes CodePathMac, limits OS to Windows, and leaves the tracked cross-platform manifest unchanged. It checks native command exit codes and required outputs. PackOnly does not check whether the existing executable is current; rebuild after source changes.

If PowerShell execution policy prevents running the script:

```powershell
powershell -ExecutionPolicy Bypass -File .\publish.ps1 -PackOnly
```

The updater stashes generated contract changes before a pull, aborts on failed commands and backs up a previously installed destination before replacing it. It does not migrate old plugin profiles. The publish.ps1 Install switch is currently not implemented; use update.ps1 or install the package instead.

## Manual development build

```sh
cargo test --workspace
cargo run -p vmix-plugin --bin typegen
cd pi
npm ci
npm run build
```

## macOS / cross-platform distribution

publish.sh attempts Windows and both macOS targets; it combines macOS binaries with lipo when available. Use `PACK=1 ./publish.sh` for packaging or `INSTALL=1 ./publish.sh` for local macOS installation. Target build failures are tolerated by the current shell script, so verify all required binaries and validate the package. The cross-platform manifest requires bin/plugin and bin/plugin.exe. The shell installation and macOS runtime are not verified in the latest QA. Network Monitor requires Windows.

## Troubleshooting

- CLI reports CodePath or CodePathMac missing: use the Windows staging packer rather than directly packing the source manifest.
- CLI reports unknown --version: use streamdeck -version with the verified CLI version.
- Existing profile shows old actions: see [Migration](MIGRATION.md).
- Connection unavailable: check TCP API, host, port and instance status; see README for logs.

## License notices

Windows staging, shell packaging, local update and the release workflow copy LICENSE-MIT, LICENSE-APACHE, NOTICE and THIRD-PARTY-LICENSES.md into the plugin. The third-party inventory is provisional; complete the license audit before public binary distribution. Verify the final archive includes the notices.
