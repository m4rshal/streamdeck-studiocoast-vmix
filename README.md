# vMix Plugin for Stream Deck

Control one or more named vMix instances from Stream Deck. The plugin combines live switching, tally feedback, configurable key sequences, audio control and network monitoring.

Plugin ID: `com.m4rshal.vmix` · Current manifest version: 0.2.1.0

## Install

Download an available package from [GitHub Releases](https://github.com/m4rshal/streamdeck-studiocoast-vmix/releases), or build a Windows package using the [build guide](docs/BUILD.md). Open the `.streamDeckPlugin` file to install it.

- Stream Deck 6.4 or later
- vMix TCP API enabled (default port 8099)
- Windows 10 or later; the source manifest also declares macOS 10.15 or later, but Windows packaging is the currently verified path. Network Monitor is Windows-only.

**Upgrading from the original plugin?** The UUID has changed. Read [Migration](docs/MIGRATION.md) before removing the old plugin.

## Quick start

1. In vMix, enable **Settings → Web Controller → TCP API**.
2. Open the plugin's Property Inspector and choose an instance. Localhost (`127.0.0.1:8099`) is preconfigured; add remote instances under **Manage instances**.
3. Add an action and select its target input, mix or bus as appropriate.
4. For Input Tally, red indicates Program, green Preview, purple both, dark neither, and hatching an unavailable instance.

## Features

- Program / Preview, transitions, overlays and output control
- Input Tally, independent feedback and ordered feedback rules
- Audio Fade Toggle: fade an input in or out with vMix's own volume ramp
- Multiple vMix instances and delayed function sequences
- Audio Control: stereo meters, dBFS, peak/clip hold and coarse/fine volume adjustment
- Network Monitor: RX/TX throughput, NIC selection, persistent scrolling NIC name and link status
- Media, replay, title, script and raw shortcut controls

See [Usage](docs/USAGE.md) for behavior and limitations.

## Audio Fade Toggle

**Audio Fade Toggle** fades one input in or out with a single key:

- Playing: fades the volume to 0, then pauses the input.
- Stopped: plays the input, then fades the volume up to the target.

The fade is a vMix `SetVolumeFade` call, so vMix runs the ramp itself and the plugin sends no volume updates while it runs. Playing or stopped is read from the XML snapshot (`state`).

Settings in the Property Inspector:

- **Fade In (ms)** and **Fade Out (ms)**: durations, up to 60000 ms.
- **Target (%)**: the fader level reached at the end of a fade in, 0–100.
- **Mode**:
  - **Play / Stop** (default): press while playing to fade out and pause; press while stopped to fade in.
  - **Play / Restart**: press while playing to restart the clip from the beginning and fade it back in.
  - **Loop / Stop**: as Play / Stop, but a fade in also turns loop on.
- **Play before Fade In**: send Play before the fade. Off only moves the volume, for an input that is already playing.
- **Pause after Fade Out**: send Pause when the fade out ends. Off leaves the input playing at 0.

A press while a fade runs on that instance is ignored. Each targeted instance fades on its own. Removing the key, or losing the connection to an instance, drops the rest of the sequence, so a Pause is not sent later.

The key lights while the input is playing and shows "Fading…" in orange during a fade.

## Windows build and packaging

From the repository root:

```powershell
npm install -g @elgato/cli
streamdeck -version
.\publish.ps1 -Pack
```

Output: `artifacts/plugin/com.m4rshal.vmix.streamDeckPlugin`.

Use `.\publish.ps1 -PackOnly` to package an existing build, or `.\update.ps1` to update, test, build and install locally. See [Build](docs/BUILD.md) for prerequisites and troubleshooting.

## Documentation

| Document | Purpose |
|---|---|
| [Build](docs/BUILD.md) | Build, package, install and troubleshooting |
| [Usage](docs/USAGE.md) | Action behavior and encoder specifications |
| [Migration](docs/MIGRATION.md) | Namespace change and profile precautions |
| [QA](docs/QA.md) | Verified results, known issues and outstanding checks |
| [Roadmap](docs/ROADMAP.md) | Proposed development priorities |
| [Changelog](CHANGELOG.md) | Development history |

For connection failures, check the instance card and logs:

- Windows: `%APPDATA%\Elgato\StreamDeck\logs\com.m4rshal.vmix.log`
- macOS: `~/Library/Logs/ElgatoStreamDeck/com.m4rshal.vmix.log`

## License

[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE). Original work by Shugo Kawamura / [MikanseiLaboratory](https://github.com/MikanseiLaboratory/streamdeck-studiocoast-vmix); modifications by m4rshal. See [NOTICE](NOTICE) and [third-party inventory](THIRD-PARTY-LICENSES.md). This is a modified fork. The third-party notice audit is incomplete; public binary distribution requires verification.
