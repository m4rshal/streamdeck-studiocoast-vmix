# Usage and action behavior

## Keypad

Use the Property Inspector to select named vMix instances, input and mix. The current manifest registers 52 keypad actions and 11 encoder actions.

- Switching: Program, Preview, Input Tally, Transition, Fade to Black, Preview Step, Quick Play.
- Output: Recording, Streaming, External, MultiCorder, Fullscreen, Snapshot.
- Overlay: toggle, in, out, off, zoom, last, preview, global All Off; main Program matching input uses Program color, other-input occupancy amber. Main Preview occupancy uses XML preview attributes; auxiliary Mix overlay feedback is unavailable.
- Audio: Mute, Solo, Bus Send, Audio Auto, Solo All Off.
- Media and production: Play, List, Loop, Playlist, Restart, Title, GO, Countdown, Browser, Script, Preset, PTZ, Replay, Replay Camera, Data Source.
- Generic and category shortcuts, plus Raw Function, expose additional vMix commands.

Input Tally supports Preview (default), Program cut or Feedback only. Program red, Preview green, both purple, neither dark, unavailable hatched.

Appearance supports status bar, full background or border; default/dynamic/hidden icon, size and position; instance labels for multiple targets; tally and idle colors; title options. Dynamic icons use a shared state only when all targets agree. Overlay title modes include Auto, Input name and None; legacy saved custom titles remain readable.

## Independent feedback and sequences

Feedback can follow the action or independently monitor tally, overlay, recording, streaming, external, fade to black, playback, input audio or input loop. Ordered rules use the first matching condition (up to 32), then fall back to the selected monitor. Input Loop can monitor a vMix input used as a script status flag; it does not inspect script runtime.

Up to 32 additional functions execute after the primary press, with a configurable delay before each step (0–60000 ms). Up/Down reorders functions and rules. Targets execute their sequences independently; repeated presses of the same running sequence are ignored. Local enqueue success is not an execution acknowledgement from vMix.

## Audio Control

Select Master, Bus or Input. Stereo samples are read from vMix TCP XML meterF1/meterF2, interpreted as linear amplitudes, then converted using 20 log10(amplitude). The central live number is the larger L/R sample, refreshed at a 200 ms cadence when samples arrive; it is not a windowed maximum or LUFS measurement. XML polling defaults to 100 ms for standard instance configuration, but actual cadence depends on configuration and traffic.

| Setting | Current behavior |
|---|---|
| Meter floor | -60 dBFS |
| Peak hold | 2 s |
| Clip hold | 3 s |
| Release | 25 dB/s |
| Fader display timeout | 1500 ms default |
| Rotate / pressed rotate | Coarse / fine volume adjustment |
| Push | Mute toggle on release if no rotation occurred |

Fader operation temporarily shows dB rather than live dBFS. Meter values and vMix UI agreement require further validation; see [QA](QA.md).

## Network Monitor (Windows)

Uses GetIfTable2 interface counters, not vMix traffic alone. Displays RX/TX Mbps and independent link-speed bars. Physical adapters are the default; virtual adapters are opt-in. Automatic selection can be cycled with the dial, or an interface can be pinned in settings.

The selected NIC name is the primary header, always visible. Long names scroll continuously right-to-left at 24 px/s with a 24 px gap; short names remain static. The scroll restarts on adapter change. Header viewport is x=8–124 px, with opaque guards protecting fixed status text. Approximate glyph widths use a monospace font. Rendering ticks every 100 ms; counter sampling is approximately 500 ms. Push temporarily shows the supplemental shortened alias. Network utilization percentages and packet-loss monitoring are not implemented as separate readouts.

## Other encoders

Volume Dial, Replay Jog, Gain Dial, Headphones Dial, Mixer Dial, Rate Dial, Replay Speed, Position Dial and Raw Function remain available alongside Audio Control and Network Monitor. Dedicated Cue Control, Custom Countdown and integrated Media Control are not yet implemented.

## Custom Countdown and Media Control

Custom Countdown: local monotonic timer. Rotate adjusts seconds (held: fine); push starts/pauses/resumes; touch resets to session preset; long touch restores configured duration. Running adjustments are configurable. Timer runtime survives page hiding if the action context is retained within the plugin process, not process restart. Push in DONE resets to ready. Changing the configured duration resets the timer. Settings persist via Stream Deck.

Media Control: select exactly one enabled instance and a timed input. Rotate seeks forward/backward (held: fine); push toggles Remain/Position without sending a vMix command; touch sends PlayPause; optional long touch sends Restart. Display mode is retained per context in the current plugin process. Offline, missing or ambiguous targets disable media commands. Transport and time come from vMix XML; unknown transport is labeled UNKNOWN. Existing Position Dial remains unchanged.

## Conditional functions and execution guard

Additional functions run after the primary press action. Each step optionally tests a condition after its delay using newly received XML. False skips the step by default or aborts when configured; unknown state always aborts. Each FUNCTION waits for its own OK/ER reply (default 5 seconds). Optional verification waits for the requested state in fresh XML; timeout aborts. A timeout applies separately to condition, reply, and verification. Other target instances continue independently; no rollback or retry. Existing steps deserialize with no condition or verification. The primary action is not conditional; use Tally with feedback-only press to run only guarded additional functions. Overlay predicates are Main only. Observed state does not prove causation. Standalone confirmation keys also use correlated replies.
