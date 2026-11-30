# vMix Plugin for StreamDeck

Stream Deck plugin for any number of named vMix instances.

Download the latest plugin from the [releases page](https://github.com/m4rshal/streamdeck-studiocoast-vmix/releases/latest).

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

- Windows: `%APPDATA%\Elgato\StreamDeck\logs\com.m4rshal.vmix.log`
- macOS: `~/Library/Logs/ElgatoStreamDeck/com.m4rshal.vmix.log`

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

Overlay Function supports toggle, in, out, off, zoom, last, preview and global All Off. Main overlay feedback distinguishes matching input (green), occupied by another input (amber), idle and disconnected. Preview and auxiliary Mix occupancy are not exposed by the current cache; these commands show neutral feedback instead. Title modes are Auto, Input name, None (legacy Manual uses Auto); saved legacy custom titles remain readable. Run `powershell -ExecutionPolicy Bypass -File .\\update.ps1` from the checkout to update, test, build and install. The updater stashes only generated contract changes and aborts on failed pull/build.

### Key sequences and independent feedback

Input Tally press supports Preview (default), Program cut, or Feedback only. Keypad feedback can follow the action or independently monitor an input tally, overlay, recording, streaming, external, fade to black, playback or input audio on the same target instances. Overlay Program uses the Program appearance color; Preview/Aux occupancy remains unknown. Additional functions run after the primary press, with a delay before each step (0–60000 ms, maximum 32). Each instance runs its own ordered sequence concurrently; repeated presses of the same sequence key are ignored while running. Success confirms local enqueue, not vMix execution acknowledgement. Encoder settings are unchanged.

### Phase 6
Main overlay preview occupancy is read from XML preview attributes; overlay ACTS messages alone cannot distinguish preview and program, so XML snapshots are authoritative. Ordered feedback rules (up to 32) use first matching state, falling back to the existing monitor. Up/Down reorders rules and additional functions, retaining each function's delay. Aux overlay feedback is still unavailable.

### Input Loop feedback (NLC migration)
Keypad Feedback Monitor and priority rules support Input Loop (Companion `isLoop`). Select the vMix input used as the script's status flag. Feedback reads the existing XML loop state, independently of the key's ScriptStart/ScriptStop action. It does not infer script state from command history or directly inspect the script runtime.

### Audio Control preparation
Shared XML snapshots now retain stereo meter samples for inputs, master and buses. Meter-only changes remain outside the legacy key fingerprint. The pure audio module provides amplitude-to-dB conversion, fader conversion, meter decay, peak/clip hold and live-number cadence. No new Encoder action is registered in this preparation commit; SDK layout, input gestures, settings and periodic rendering are follow-up integration work. Meter scaling and bus XML tags need live vMix verification.

### Phase 6 — Encoder / Touch Strip P0
- Added `Audio Control` Encoder action with 200×100 stereo meter feedback, dBFS readout, peak/clip hold, dB-based coarse/fine volume changes, mute-on-release, and configurable display options.
- Added `Network Monitor` Encoder action using Windows `GetIfTable2` interface statistics, shared 500 ms sampling, RX/TX Mbps, independent link-speed bars, NIC pinning/cycling, and link-down handling.
- Encoder gesture handling now consumes `dialRotate.pressed`, `dialUp`, and `touchTap.hold`; a dial press is dispatched on release only if no rotation occurred, preventing mute-toggle collisions during fine adjustment.
- Meter-only XML samples are broadcast separately from display-state changes and shared across Audio Control instances.
- Added pure tests for dB conversion, gesture conflict prevention, network throughput math, and encoder layout rendering. Build and device QA remain pending.

### Plugin namespace migration

The plugin and all action UUIDs now use `com.m4rshal.vmix`. Existing profiles using `dev.mikanseilaboratory.vmix` are not automatically migrated. Back up/export profiles before replacing the old plugin; migrate action UUIDs and global settings separately, or recreate the actions. The old installation is not automatically deleted.
