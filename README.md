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

### Audio Fade Toggle

**Audio Fade Toggle** fades one input in or out with a single key:

- Playing: fades the volume to 0, then pauses the input.
- Stopped: plays the input, then fades the volume up to the target.

The fade is a vMix `SetVolumeFade` call, so vMix runs the ramp itself and the plugin sends no volume updates while it runs. Playing or stopped is read from the XML snapshot.

Settings in the Property Inspector:

- **Fade In (ms)** and **Fade Out (ms)**: durations, up to 60000 ms.
- **Target (%)**: the fader level reached at the end of a fade in, 0–100.
- **Play before Fade In**: send Play before the fade. Off only moves the volume, for an input that is already playing.
- **Pause after Fade Out**: send Pause when the fade out ends. Off leaves the input playing at 0.

A press while a fade runs on that instance is ignored. Each targeted instance fades on its own. Removing the key, or losing the connection to an instance, drops the rest of the sequence, so a Pause is not sent later.

The key lights while the input is playing and shows "Fading…" in orange during a fade.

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
