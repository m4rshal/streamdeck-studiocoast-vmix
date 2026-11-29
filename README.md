# vMix Plugin for StreamDeck

Stream Deck plugin for any number of named vMix instances.

Download the latest plugin from the [releases page](https://github.com/MikanseiLaboratory/streamdeck-studiocoast-vmix/releases/latest).

## Requirements

- Stream Deck 6.4+
- vMix with the TCP API enabled (Settings → Web Controller, port 8099)
- Windows 10 or macOS 10.15+

## Use

1. In vMix, enable **Settings → Web Controller → TCP API**.
2. `127.0.0.1:8099` is already listed. Other machines are added by IP address from **Manage instances**.
3. Choose a target. Input and Mix lists come from that vMix.

### Input Tally

Use **Input Tally** for an input key that shows both output states at once:

- Red: the selected input is on Program.
- Green: the selected input is on Preview.
- Purple: the selected input is on both.
- Dark: the selected input is on neither.
- Hatched: the target vMix instance is unavailable.

Pressing the key sends the selected input to Preview. Configure its input and mix in the Property Inspector.

If it stays on Connecting or Unreachable, the reason is on the instance card. The same lines are appended to:

- Windows: `%APPDATA%\Elgato\StreamDeck\logs\dev.mikanseilaboratory.vmix.log`
- macOS: `~/Library/Logs/ElgatoStreamDeck/dev.mikanseilaboratory.vmix.log`

## Build

`vmix-rs` is pulled from GitHub at the revision pinned in `Cargo.toml`.

```sh
cargo test --workspace
cargo run -p vmix-plugin --bin typegen
cd pi && npm install && npm run build
```

`INSTALL=1 ./publish.sh` installs the local build.

## License

[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).

### Key appearance

Each keypad action has an Appearance section: status bar, full background or border; default, dynamic or hidden icon; icon size and position; instance label (multiple targets only); tally and idle colors; default, input name, custom or hidden title. Dynamic icons use a common state only when all targeted instances agree. Existing settings default to the original appearance. Encoder feedback is unchanged.

### Overlay and Windows updates

Overlay Function supports toggle, in, out, off, zoom, last, preview and global All Off. Main overlay feedback distinguishes matching input (green), occupied by another input (amber), idle and disconnected. Preview and auxiliary Mix occupancy are not exposed by the current cache; these commands show neutral feedback instead. Title modes are Auto, Input name, Manual (native Stream Deck title), None; saved legacy custom titles remain readable. Run `powershell -ExecutionPolicy Bypass -File .\\update.ps1` from the checkout to update, test, build and install. The updater stashes only generated contract changes and aborts on failed pull/build.
