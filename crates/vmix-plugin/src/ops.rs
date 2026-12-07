use std::time::Duration;

use urlencoding::encode;
use vmix_pool::{
    acts_preview_name, acts_program_name, normalize_amplitude, tcp_mix_value, Command, VmixState,
};

use crate::contracts::{ActionParams, ShortcutCall};
use crate::kind::ActionKind;
use crate::render::SegmentState;

pub fn event_affects(kind: ActionKind, name: &str) -> bool {
    match kind {
        ActionKind::Program => name == "Input" || name.starts_with("InputMix"),
        ActionKind::Preview => name == "InputPreview" || name.starts_with("InputPreviewMix"),
        ActionKind::Tally => {
            name == "Input"
                || name.starts_with("InputMix")
                || name == "InputPreview"
                || name.starts_with("InputPreviewMix")
        }
        ActionKind::Overlay => name.starts_with("Overlay"),
        ActionKind::FadeToBlack => name == "FadeToBlack",
        ActionKind::Recording => name == "Recording",
        ActionKind::Streaming => name == "Streaming",
        ActionKind::External => name == "External",
        ActionKind::Fullscreen => name == "Fullscreen",
        ActionKind::Replay => name == "ReplayPlaying",
        ActionKind::Mute => {
            name == "InputAudio"
                || name == "MasterAudio"
                || (name.starts_with("Bus")
                    && name.ends_with("Audio")
                    && !name.starts_with("Input"))
        }
        ActionKind::Solo => name == "InputSolo" || name.ends_with("Solo"),
        ActionKind::BusSend => name.starts_with("InputBus") || name == "InputMasterAudio",
        ActionKind::Play => name == "InputPlaying",
        ActionKind::Volume | ActionKind::AudioControl => {
            name.ends_with("Volume")
                || name == "InputAudio"
                || name == "MasterAudio"
                || (name.starts_with("Bus")
                    && name.ends_with("Audio")
                    && !name.starts_with("Input"))
        }
        ActionKind::ReplayJog | ActionKind::ReplaySpeed => name == "ReplayPlaying",
        ActionKind::Headphones => name.ends_with("Headphones"),
        ActionKind::Position => name == "InputPlaying",
        ActionKind::Gain | ActionKind::Mixer | ActionKind::Rate => false,
        ActionKind::MultiCorder | ActionKind::List | ActionKind::Title => false,
        ActionKind::Transition
        | ActionKind::Shortcut
        | ActionKind::Raw
        | ActionKind::RawDial
        | ActionKind::Loop
        | ActionKind::Playlist
        | ActionKind::Restart
        | ActionKind::QuickPlay
        | ActionKind::Snapshot
        | ActionKind::Go
        | ActionKind::Countdown
        | ActionKind::Browser
        | ActionKind::Script
        | ActionKind::Preset
        | ActionKind::PreviewStep
        | ActionKind::Ptz
        | ActionKind::ReplayCamera
        | ActionKind::AudioAuto
        | ActionKind::SoloAllOff
        | ActionKind::DataSource
        | ActionKind::CustomCountdown
        | ActionKind::MediaControl
        | ActionKind::NetworkMonitor
        | ActionKind::AudioFade => false,
    }
}

/// Feedback override uses independent input/mix/channel settings but the same instance targets.
pub fn feedback_spec(kind: ActionKind, params: &ActionParams) -> (ActionKind, ActionParams) {
    if kind.is_dial() { return (kind, params.clone()); }
    let monitor = match params.feedback_kind.as_str() {
        "tally" => ActionKind::Tally,
        "overlay" => ActionKind::Overlay,
        "recording" => ActionKind::Recording,
        "streaming" => ActionKind::Streaming,
        "external" => ActionKind::External,
        "fadetoblack" => ActionKind::FadeToBlack,
        "play" => ActionKind::Play,
        "loop" => ActionKind::Loop,
        "mute" => ActionKind::Mute,
        _ => return (kind, params.clone()),
    };
    let monitor_params = ActionParams {
        input: params.feedback_input.clone(),
        mix: params.feedback_mix,
        overlay: params.feedback_overlay,
        ..ActionParams::default()
    };
    (monitor, monitor_params)
}

/// Ordered rules override the existing monitor only when their predicate matches.
pub fn evaluate_feedback(kind: ActionKind, params: &ActionParams, state: &VmixState, connected: bool) -> SegmentState {
    if !connected { return SegmentState::Unavailable; }
    if !kind.is_dial() {
        for rule in params.feedback_rules.iter().take(32) {
            if rule.kind.is_empty() { continue; }
            let spec = ActionParams {
                feedback_kind: rule.kind.clone(), feedback_input: rule.input.clone(),
                feedback_mix: rule.mix, feedback_overlay: rule.overlay,
                ..ActionParams::default()
            };
            let (monitor, spec) = feedback_spec(kind, &spec);
            let result = segment_for(monitor, &spec, state, true);
            let matched = match rule.when.as_str() {
                "program" => matches!(result, SegmentState::Program | SegmentState::ProgramAndPreview),
                "preview" => matches!(result, SegmentState::Preview | SegmentState::ProgramAndPreview),
                "both" => result == SegmentState::ProgramAndPreview,
                "inactive" => result == SegmentState::Inactive,
                "occupied" => result == SegmentState::Intermediate,
                _ => matches!(result, SegmentState::Active | SegmentState::Program | SegmentState::Preview | SegmentState::ProgramAndPreview),
            };
            if matched { return result; }
        }
    }
    let (monitor, spec) = feedback_spec(kind, params);
    segment_for(monitor, &spec, state, true)
}

pub fn segment_for(
    kind: ActionKind,
    params: &ActionParams,
    state: &VmixState,
    connected: bool,
) -> SegmentState {
    if !connected {
        return SegmentState::Unavailable;
    }
    if needs_mix(kind) && !state.mix_available(params.mix)
        && !(kind == ActionKind::Overlay && matches!(params.overlay_mode.as_str(), "alloff" | "out" | "off" | "zoom" | "preview")) {
        return SegmentState::Unavailable;
    }
    match kind {
        ActionKind::Program => lit_input(
            state.program.get(&params.mix).copied(),
            state,
            &params.input,
            params.mix,
        ),
        ActionKind::Preview => lit_input(
            state.preview.get(&params.mix).copied(),
            state,
            &params.input,
            params.mix,
        ),
        ActionKind::Tally => {
            let Some(wanted) = state.resolve_spec(&params.input, params.mix) else {
                return SegmentState::Inactive;
            };
            let program = state.program.get(&params.mix).copied() == Some(wanted);
            let preview = state.preview.get(&params.mix).copied() == Some(wanted);
            match (program, preview) {
                (true, true) => SegmentState::ProgramAndPreview,
                (true, false) => SegmentState::Program,
                (false, true) => SegmentState::Preview,
                (false, false) => SegmentState::Inactive,
            }
        }
        ActionKind::Overlay => {
            if params.overlay_mode == "alloff" {
                return match (!state.overlays.is_empty(), !state.preview_overlays.is_empty()) {
                    (true, true) => SegmentState::ProgramAndPreview,
                    (true, false) => SegmentState::Program,
                    (false, true) => SegmentState::Preview,
                    _ => SegmentState::Inactive,
                };
            }
            if params.mix != 0 && matches!(params.overlay_mode.as_str(), "toggle" | "in" | "last" | "") {
                return SegmentState::Neutral;
            }
            let channel = params.overlay.clamp(1, 8);
            let pgm = state.overlays.get(&channel).copied();
            let pvw = state.preview_overlays.get(&channel).copied();
            let any = matches!(params.overlay_mode.as_str(), "out" | "off" | "zoom" | "last") || params.input.trim().is_empty();
            let wanted = aimed(state, params);
            let matches = |current: Option<u16>| current.is_some() && (any || current == wanted);
            match (matches(pgm), matches(pvw)) {
                (true, true) => SegmentState::ProgramAndPreview,
                (true, false) => SegmentState::Program,
                (false, true) => SegmentState::Preview,
                _ if pgm.is_some() || pvw.is_some() => SegmentState::Intermediate,
                _ => SegmentState::Inactive,
            }
        }
        ActionKind::FadeToBlack => flag(state.fade_to_black),
        ActionKind::Recording => flag(state.recording),
        ActionKind::Streaming => flag(state.streaming),
        ActionKind::External => flag(state.external),
        ActionKind::Fullscreen => flag(state.fullscreen),
        ActionKind::MultiCorder => flag(state.multi_corder),
        ActionKind::Replay => flag(state.replay_playing),
        ActionKind::Mute => match audible(state, params) {
            Some(false) => SegmentState::Active,
            _ => SegmentState::Inactive,
        },
        // Lit while the XML reports the input as running. Fading is shown by the runtime.
        ActionKind::AudioFade => flag(audio_fade_playing(state, params) == Some(true)),
        ActionKind::Solo => flag(solo_on(state, params)),
        ActionKind::BusSend => flag(bus_send_on(state, params)),
        ActionKind::Play => {
            let Some(input) = aimed(state, params) else {
                return SegmentState::Inactive;
            };
            flag(state.input_playing.get(&input).copied().unwrap_or(false))
        }
        ActionKind::List => {
            let Some(input) = aimed(state, params) else {
                return SegmentState::Inactive;
            };
            let current = state
                .inputs
                .iter()
                .find(|item| item.number == input)
                .and_then(|item| item.selected_index.clone());
            if params.index.trim().is_empty() {
                return SegmentState::Neutral;
            }
            if current.as_deref() == Some(params.index.trim()) {
                SegmentState::Active
            } else {
                SegmentState::Inactive
            }
        }
        ActionKind::Loop => match aimed(state, params) {
            Some(input) => flag(state.input_loop.get(&input).copied().unwrap_or(false)),
            None => SegmentState::Inactive,
        },
        ActionKind::Playlist => match params.command_mode.as_str() {
            "next" | "previous" => SegmentState::Neutral,
            _ => flag(state.playlist),
        },
        ActionKind::ReplayJog | ActionKind::ReplaySpeed => flag(state.replay_playing),
        ActionKind::Volume => match audible(state, params) {
            Some(false) => SegmentState::Inactive,
            Some(true) => SegmentState::Active,
            None => SegmentState::Inactive,
        },
        ActionKind::Transition
        | ActionKind::Title
        | ActionKind::Shortcut
        | ActionKind::Raw
        | ActionKind::RawDial
        | ActionKind::AudioControl
        | ActionKind::CustomCountdown
        | ActionKind::MediaControl
        | ActionKind::NetworkMonitor
        | ActionKind::Gain
        | ActionKind::Headphones
        | ActionKind::Mixer
        | ActionKind::Rate
        | ActionKind::Position
        | ActionKind::Restart
        | ActionKind::QuickPlay
        | ActionKind::Snapshot
        | ActionKind::Go
        | ActionKind::Countdown
        | ActionKind::Browser
        | ActionKind::Script
        | ActionKind::Preset
        | ActionKind::PreviewStep
        | ActionKind::Ptz
        | ActionKind::ReplayCamera
        | ActionKind::AudioAuto
        | ActionKind::SoloAllOff
        | ActionKind::DataSource => SegmentState::Neutral,
    }
}

pub fn title_for(kind: ActionKind, params: &ActionParams, state: &VmixState) -> String {
    match kind {
        ActionKind::Volume | ActionKind::AudioControl => format!("{}%", level_to_percent(volume_level(state, params))),
        ActionKind::Headphones => format!("{}%", level_to_percent(headphones_level(state, params))),
        ActionKind::Gain => gain_level(state, params)
            .map(|gain| format!("{gain:.1} dB"))
            .unwrap_or_default(),
        ActionKind::Rate => rate_level(state, params)
            .map(|rate| format!("{rate:.2}x"))
            .unwrap_or_default(),
        ActionKind::ReplaySpeed => replay_speed_level(state, params)
            .map(replay_speed_percent)
            .unwrap_or_default(),
        ActionKind::Position => format_timestamp(position_level(state, params).0),
        ActionKind::ReplayJog => {
            if state.replay_playing {
                "▶".into()
            } else {
                "❚❚".into()
            }
        }
        // Clip time left, like Play. Without a known duration, name the next fade instead.
        ActionKind::AudioFade => {
            let (position, duration) = position_level(state, params);
            if duration > 0 {
                format_timestamp(duration.saturating_sub(position))
            } else if audio_fade_playing(state, params) == Some(true) {
                "Fade Out".into()
            } else {
                "Fade In".into()
            }
        }
        ActionKind::Shortcut => shortcut_name(params),
        ActionKind::Play => play_title(params, state),
        ActionKind::Loop
        | ActionKind::Restart
        | ActionKind::QuickPlay
        | ActionKind::Go
        | ActionKind::AudioAuto => aimed(state, params)
            .map(|number| number.to_string())
            .unwrap_or_else(|| params.input.clone()),
        ActionKind::Playlist => {
            if state.playlist {
                "On".into()
            } else {
                "Off".into()
            }
        }
        ActionKind::ReplayCamera => {
            let camera = camera_number(params);
            match params.channel.trim().to_ascii_lowercase().as_str() {
                "a" | "b" | "c" | "d" => format!(
                    "{}{camera}",
                    params.channel.trim().chars().next().unwrap_or('A').to_ascii_uppercase()
                ),
                _ => camera.to_string(),
            }
        }
        ActionKind::Program | ActionKind::Preview | ActionKind::Tally | ActionKind::Mute => aimed(state, params)
            .map(|number| number.to_string())
            .unwrap_or_else(|| params.input.clone()),
        ActionKind::Overlay if params.overlay_mode == "alloff" => "ALL OFF".into(),
        ActionKind::Overlay => format!("OL{}", params.overlay.clamp(1, 8)),
        ActionKind::List => aimed(state, params)
            .and_then(|input| {
                state
                    .inputs
                    .iter()
                    .find(|item| item.number == input)
                    .and_then(|item| item.selected_index.clone())
            })
            .unwrap_or_default(),
        _ => String::new(),
    }
}

pub fn command_for(kind: ActionKind, params: &ActionParams) -> Option<Command> {
    if kind == ActionKind::Overlay && matches!(params.overlay_mode.as_str(), "toggle" | "in" | "preview" | "") && params.input.trim().is_empty() {
        return None;
    }
    let function = match kind {
        ActionKind::Program => program_function(params),
        ActionKind::Tally if params.tally_press == "none" => return None,
        ActionKind::Tally if params.tally_press == "program" => program_function(params),
        ActionKind::Preview | ActionKind::Tally => "PreviewInput".to_string(),
        ActionKind::Transition => transition_function(params),
        ActionKind::FadeToBlack => "FadeToBlack".into(),
        ActionKind::Overlay => overlay_function(params),
        ActionKind::Recording => "StartStopRecording".into(),
        ActionKind::Streaming => "StartStopStreaming".into(),
        ActionKind::External => "StartStopExternal".into(),
        ActionKind::MultiCorder => "StartStopMultiCorder".into(),
        ActionKind::Fullscreen => "Fullscreen".into(),
        ActionKind::Replay => replay_function(params),
        ActionKind::Mute => mute_function(params),
        ActionKind::Solo => solo_function(params),
        ActionKind::BusSend => "AudioBus".into(),
        ActionKind::Play => "PlayPause".into(),
        ActionKind::List => list_function(params),
        ActionKind::Title => title_function(params),
        ActionKind::Loop => loop_function(params),
        ActionKind::Playlist => playlist_function(params),
        ActionKind::Restart => "Restart".into(),
        ActionKind::QuickPlay => "QuickPlay".into(),
        ActionKind::Snapshot => snapshot_function(params),
        ActionKind::Go => "GO".into(),
        ActionKind::Countdown => countdown_function(params),
        ActionKind::Browser => browser_function(params),
        ActionKind::Script => script_function(params),
        ActionKind::Preset => preset_function(params),
        ActionKind::PreviewStep => preview_step_function(params),
        ActionKind::Ptz => ptz_function(params),
        ActionKind::ReplayCamera => replay_camera_function(params),
        ActionKind::AudioAuto => audio_auto_function(params),
        ActionKind::SoloAllOff => "SoloAllOff".into(),
        ActionKind::DataSource => data_source_function(params),
        ActionKind::Shortcut => {
            let (name, query) = shortcut_parts(params)?;
            return Some(Command::Function { name, query });
        }
        ActionKind::Raw => return raw_function(&params.raw),
        // Fades are multi-step sequences run by the plugin runtime; see `fade_steps`.
        ActionKind::RawDial
        | ActionKind::Volume
        | ActionKind::AudioControl
        | ActionKind::CustomCountdown
        | ActionKind::MediaControl
        | ActionKind::NetworkMonitor
        | ActionKind::ReplayJog
        | ActionKind::Gain
        | ActionKind::Headphones
        | ActionKind::Mixer
        | ActionKind::Rate
        | ActionKind::ReplaySpeed
        | ActionKind::Position
        | ActionKind::AudioFade => return None,
    };
    Some(Command::Function {
        name: function,
        query: query_for(kind, params),
    })
}

pub fn volume_command(params: &ActionParams, percent: u8) -> Command {
    let value = percent.to_string();
    let (name, query) = match params.audio_target.as_str() {
        "master" => (
            "SetMasterVolume".to_string(),
            Some(format!("Value={value}")),
        ),
        "bus" => (
            format!("SetBus{}Volume", bus_letter(params)),
            Some(format!("Value={value}")),
        ),
        _ => {
            let input = command_input(params.input.trim());
            (
                "SetVolume".to_string(),
                Some(join_query(&[("Value", value.as_str()), ("Input", input.as_str())])),
            )
        }
    };
    Command::Function {
        name,
        query: query.filter(|query| !query.is_empty()),
    }
}

fn volume_command_precise(params: &ActionParams, percent: f32) -> Command {
    // vMix Set*Volume functions use the integer 0–100 fader value.
    // Keep the dB-domain calculation precise internally, then quantize at the API boundary.
    let value = percent.round().clamp(0.0, 100.0).to_string();
    let (name, query) = match params.audio_target.as_str() {
        "master" => ("SetMasterVolume".to_string(), Some(format!("Value={value}"))),
        "bus" => (format!("SetBus{}Volume", bus_letter(params)), Some(format!("Value={value}"))),
        _ => {
            let input = command_input(params.input.trim());
            ("SetVolume".to_string(), Some(join_query(&[("Value", value.as_str()), ("Input", input.as_str())])))
        }
    };
    Command::Function { name, query: query.filter(|query| !query.is_empty()) }
}

pub fn mute_command(params: &ActionParams) -> Command {
    Command::Function {
        name: mute_function(params),
        query: query_for(ActionKind::Mute, params),
    }
}

/// Longest ramp the Audio Fade Toggle sends. Larger inspector values are clamped.
pub const MAX_FADE_MS: u32 = 60_000;

/// One step of an Audio Fade Toggle press. The runtime runs them in order.
#[derive(Clone, Debug)]
pub enum FadeStep {
    Send(Command),
    Wait(Duration),
}

/// Playing state from the XML snapshot. `None` when the input cannot be resolved.
pub fn audio_fade_playing(state: &VmixState, params: &ActionParams) -> Option<bool> {
    let input = aimed(state, params)?;
    Some(
        state
            .input_transport
            .get(&input)
            .is_some_and(|transport| transport.eq_ignore_ascii_case("running")),
    )
}

/// Steps for one press, by `fade_mode`:
/// - `playStop` (default): Fade Out when playing, otherwise Fade In.
/// - `playRestart`: when playing, restart the clip from the beginning and fade it back in
///   (no fade out). When stopped, Fade In as usual.
/// - `loopStop`: as `playStop`, but a Fade In also turns loop on first.
pub fn audio_fade_steps(params: &ActionParams, playing: bool) -> Vec<FadeStep> {
    match (playing, params.fade_mode.as_str()) {
        (true, "playRestart") => fade_in_steps(params, FadeIn::Restart),
        (true, _) => fade_out_steps(params),
        (false, "loopStop") => fade_in_steps(params, FadeIn::PlayLooped),
        (false, _) => fade_in_steps(params, FadeIn::Play),
    }
}

#[derive(Clone, Copy)]
enum FadeIn {
    /// Play first when `start_before_fade_in` is on.
    Play,
    /// Turn loop on, then play (always, as the mode asks for it).
    PlayLooped,
    /// Restart the clip from its beginning, then fade in.
    Restart,
}

/// vMix ramps from the current level itself, so no client-side stepping or polling is needed.
fn fade_out_steps(params: &ActionParams) -> Vec<FadeStep> {
    let input = fade_input(params);
    let ms = params.fade_out_ms.min(MAX_FADE_MS);
    let mut steps = vec![FadeStep::Send(set_volume_fade("0", ms, &input))];
    steps.push(FadeStep::Wait(Duration::from_millis(u64::from(ms))));
    if params.stop_after_fade_out {
        // Stop: pause, then rewind so the next Play starts from the beginning.
        steps.push(FadeStep::Send(input_function("Pause", &input)));
        steps.push(FadeStep::Send(Command::Function {
            name: "SetPosition".into(),
            query: Some(join_query(&[("Value", "0"), ("Input", input.as_str())])),
        }));
    }
    steps
}

fn fade_in_steps(params: &ActionParams, how: FadeIn) -> Vec<FadeStep> {
    let input = fade_input(params);
    let ms = params.fade_in_ms.min(MAX_FADE_MS);
    let target = params.target_volume.min(100).to_string();
    let mut steps = Vec::new();
    match how {
        FadeIn::PlayLooped => {
            steps.push(FadeStep::Send(input_function("LoopOn", &input)));
            steps.push(FadeStep::Send(input_function("Play", &input)));
        }
        FadeIn::Restart => steps.push(FadeStep::Send(input_function("Restart", &input))),
        FadeIn::Play if params.start_before_fade_in => {
            steps.push(FadeStep::Send(input_function("Play", &input)));
        }
        FadeIn::Play => {}
    }
    steps.push(FadeStep::Send(Command::Function {
        name: "SetVolume".into(),
        query: Some(join_query(&[("Value", "0"), ("Input", input.as_str())])),
    }));
    steps.push(FadeStep::Send(set_volume_fade(&target, ms, &input)));
    steps.push(FadeStep::Wait(Duration::from_millis(u64::from(ms))));
    steps
}

fn fade_input(params: &ActionParams) -> String {
    command_input(params.input.trim())
}

fn set_volume_fade(value: &str, ms: u32, input: &str) -> Command {
    let value = format!("{value},{ms}");
    Command::Function {
        name: "SetVolumeFade".into(),
        query: Some(join_query(&[("Value", value.as_str()), ("Input", input)])),
    }
}

fn input_function(name: &str, input: &str) -> Command {
    Command::Function {
        name: name.into(),
        query: Some(join_query(&[("Input", input)])).filter(|query| !query.is_empty()),
    }
}

pub fn jog_command(params: &ActionParams, ticks: i32) -> Command {
    let step = if params.step <= 0.0 { 1.0 } else { params.step };
    let frames = (ticks as f32 * step).round() as i32;
    let value = frames.to_string();
    let channel = replay_channel(params);
    Command::Function {
        name: "ReplayJumpFrames".into(),
        query: Some(join_query(&[
            ("Value", value.as_str()),
            ("Channel", channel.as_str()),
        ]))
        .filter(|query| !query.is_empty()),
    }
}

pub fn jog_press_command(params: &ActionParams) -> Command {
    let channel = replay_channel(params);
    Command::Function {
        name: "ReplayPlayPause".into(),
        query: Some(format!("Channel={channel}")),
    }
}

pub fn dial_level(kind: ActionKind, params: &ActionParams, state: &VmixState) -> Option<f32> {
    match kind {
        ActionKind::Volume | ActionKind::AudioControl => Some(amplitude_to_fader(volume_level(state, params))),
        ActionKind::Headphones => Some(amplitude_to_fader(headphones_level(state, params))),
        ActionKind::Gain => gain_level(state, params).map(|gain| (gain / 24.0).clamp(0.0, 1.0)),
        ActionKind::Rate => {
            rate_level(state, params).map(|rate| (rate / rate_max(params)).clamp(0.0, 1.0))
        }
        ActionKind::ReplaySpeed => {
            replay_speed_level(state, params).map(|speed| (speed / 4.0).clamp(0.0, 1.0))
        }
        ActionKind::Position => {
            let (position, duration) = position_level(state, params);
            if duration == 0 {
                Some(0.0)
            } else {
                Some((position as f32 / duration as f32).clamp(0.0, 1.0))
            }
        }
        ActionKind::ReplayJog => Some(if state.replay_playing { 1.0 } else { 0.0 }),
        ActionKind::Mixer => None,
        _ => None,
    }
}

fn mixer_adjusted_percent(last_fader: Option<f32>, ticks: i32, step: f32) -> u8 {
    adjusted_percent(fader_to_amplitude(last_fader.unwrap_or(0.5)), ticks, step)
}

pub fn rotate_command(
    kind: ActionKind,
    params: &ActionParams,
    state: &VmixState,
    ticks: i32,
) -> Option<Command> {
    match kind {
        ActionKind::Volume => Some(volume_command(
            params,
            adjusted_percent(volume_level(state, params), ticks, params.step),
        )),
        ActionKind::AudioControl => Some(audio_control_volume_command(params, state, ticks, false)),
        ActionKind::Headphones => Some(headphones_command(
            params,
            adjusted_percent(headphones_level(state, params), ticks, params.step),
        )),
        ActionKind::Mixer => Some(mixer_command(
            params,
            mixer_adjusted_percent(None, ticks, params.step),
        )),
        ActionKind::Gain => Some(gain_command(
            params,
            adjust_range(
                gain_level(state, params).unwrap_or(0.0),
                ticks,
                dial_step(kind, params),
                0.0,
                24.0,
            ),
        )),
        ActionKind::Rate => Some(rate_command(
            params,
            adjust_range(
                rate_level(state, params).unwrap_or(1.0),
                ticks,
                dial_step(kind, params),
                rate_min(params),
                rate_max(params),
            ),
        )),
        ActionKind::ReplaySpeed => {
            let delta = ticks as f32 * dial_step(kind, params);
            if delta == 0.0 {
                None
            } else {
                Some(replay_speed_command(params, delta))
            }
        }
        ActionKind::Position => {
            let (position, duration) = position_level(state, params);
            let step = dial_step(kind, params).round() as i64;
            let next = (position as i64 + ticks as i64 * step).max(0) as u64;
            let next = if duration > 0 {
                next.min(duration)
            } else {
                next
            };
            Some(position_command(params, next))
        }
        ActionKind::ReplayJog => Some(jog_command(params, ticks)),
        _ => None,
    }
}

pub fn rotate_commands(
    kind: ActionKind,
    params: &ActionParams,
    state: &VmixState,
    ticks: i32,
) -> Vec<Command> {
    rotate_commands_pressed(kind, params, state, ticks, false)
}

pub fn rotate_commands_pressed(
    kind: ActionKind,
    params: &ActionParams,
    state: &VmixState,
    ticks: i32,
    pressed: bool,
) -> Vec<Command> {
    if kind == ActionKind::AudioControl {
        return vec![audio_control_volume_command(params, state, ticks, pressed)];
    }
    if kind == ActionKind::RawDial {
        let raw = if ticks > 0 {
            params.raw_rotate_up.as_str()
        } else {
            params.raw_rotate_down.as_str()
        };
        return raw_rotate_commands(raw, ticks);
    }
    rotate_command(kind, params, state, ticks)
        .into_iter()
        .collect()
}

pub fn touch_command(kind: ActionKind, params: &ActionParams, hold: bool) -> Option<Command> {
    if kind == ActionKind::AudioControl { return None; }
    if kind == ActionKind::RawDial && hold { return raw_function(&params.raw_long_touch); }
    if kind == ActionKind::RawDial {
        raw_function(&params.raw_touch)
    } else {
        press_command(kind, params)
    }
}

pub fn key_release_command(kind: ActionKind, params: &ActionParams) -> Option<Command> {
    if kind == ActionKind::Raw {
        let raw = params.raw_release.trim();
        if !raw.is_empty() {
            return raw_function(raw);
        }
    }
    release_command(&params.release)
}

pub fn release_command(call: &ShortcutCall) -> Option<Command> {
    if call.function_name.trim().is_empty() {
        None
    } else {
        command_from_call(call, None)
    }
}

fn raw_rotate_commands(raw: &str, ticks: i32) -> Vec<Command> {
    if ticks == 0 {
        return Vec::new();
    }
    let Some(Command::Function { name, query }) = raw_function(raw) else {
        return Vec::new();
    };
    if shortcut_takes_value(&name) && !query_has_value(query.as_deref()) {
        return vec![Command::Function {
            name,
            query: Some(with_tick_value(query, ticks)),
        }];
    }
    if shortcut_takes_value(&name) {
        return vec![Command::Function { name, query }];
    }
    let times = ticks.unsigned_abs() as usize;
    (0..times)
        .map(|_| Command::Function {
            name: name.clone(),
            query: query.clone(),
        })
        .collect()
}

fn query_has_value(query: Option<&str>) -> bool {
    query.is_some_and(|query| {
        query.split('&').any(|piece| {
            piece.split_once('=').is_some_and(|(key, value)| {
                key.eq_ignore_ascii_case("value") && !value.trim().is_empty()
            })
        })
    })
}

fn with_tick_value(query: Option<String>, ticks: i32) -> String {
    let value = format!("Value={ticks}");
    let kept = query
        .unwrap_or_default()
        .split('&')
        .filter(|piece| !piece.is_empty())
        .filter(|piece| {
            !piece.split_once('=').is_some_and(|(key, value)| {
                key.eq_ignore_ascii_case("value") && value.trim().is_empty()
            })
        })
        .collect::<Vec<_>>()
        .join("&");
    if kept.is_empty() {
        value
    } else {
        format!("{kept}&{value}")
    }
}

fn shortcut_takes_value(name: &str) -> bool {
    vmix_rs::shortcuts::find(name).is_some_and(|shortcut| {
        shortcut
            .parameters
            .iter()
            .any(|parameter| matches!(parameter, vmix_rs::shortcuts::Parameter::Value))
    })
}

pub fn command_from_call(call: &ShortcutCall, value_override: Option<&str>) -> Option<Command> {
    let line = call.function_name.trim();
    if line.is_empty() {
        return None;
    }
    if shortcut_line_is_complete(line) {
        let (name, query) = split_shortcut_line(line)?;
        if name.is_empty() {
            return None;
        }
        return Some(Command::Function {
            name,
            query: if query.is_empty() { None } else { Some(query) },
        });
    }
    let value = value_override.unwrap_or(call.value.trim());
    let query = fields_query(
        call.input.trim(),
        value,
        call.channel.trim(),
        call.mix,
        call.duration_ms.trim(),
        call.selected_name.trim(),
        call.extra.trim(),
    );
    Some(Command::Function {
        name: line.to_string(),
        query: if query.is_empty() { None } else { Some(query) },
    })
}

fn raw_function(raw: &str) -> Option<Command> {
    let line = raw.lines().find(|line| !line.trim().is_empty())?.trim();
    let line = strip_function_word(line).trim();
    if line.is_empty() {
        return None;
    }
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("function=") || line.contains("://") {
        let (name, query) = split_shortcut_line(line)?;
        if name.is_empty() {
            return None;
        }
        return Some(Command::Function {
            name,
            query: if query.is_empty() { None } else { Some(query) },
        });
    }
    let (name, query) = line.split_once('&').unwrap_or((line, ""));
    let name = name.trim();
    if name.is_empty() || name.contains('=') {
        return None;
    }
    let query = query.trim();
    Some(Command::Function {
        name: name.to_string(),
        query: if query.is_empty() {
            None
        } else {
            Some(query.to_string())
        },
    })
}

pub fn press_command(kind: ActionKind, params: &ActionParams) -> Option<Command> {
    match kind {
        ActionKind::Volume | ActionKind::AudioControl => Some(mute_command(params)),
        ActionKind::ReplayJog | ActionKind::ReplaySpeed | ActionKind::Position => {
            Some(jog_press_command(params))
        }
        ActionKind::Gain => Some(gain_command(params, 0.0)),
        ActionKind::Rate => Some(rate_command(params, 1.0)),
        ActionKind::Headphones => Some(headphones_command(params, 100)),
        ActionKind::Mixer => Some(mixer_command(params, 100)),
        ActionKind::RawDial => raw_function(&params.raw_push),
        _ => None,
    }
}

/// vMix UI fader 0–1 from stored amplitude 0–1.
/// Official: Volume = (Amplitude ^ 0.25) * 100.
pub fn amplitude_to_fader(amplitude: f32) -> f32 {
    normalize_amplitude(amplitude).powf(0.25)
}

/// ACTS/XML volume is amplitude. Shortcuts and the dial use the UI fader 0–100.
pub fn level_to_percent(level: f32) -> u8 {
    (amplitude_to_fader(level) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u8
}

pub fn adjusted_percent(level: f32, ticks: i32, step: f32) -> u8 {
    let current = level_to_percent(level) as f32;
    let step = if step <= 0.0 { 1.0 } else { step };
    (current + ticks as f32 * step).round().clamp(0.0, 100.0) as u8
}

pub fn audio_observed_db(state: &VmixState, params: &ActionParams) -> Option<f32> {
    let amplitude = match params.audio_target.as_str() {
        "master" => state.master_audio_known.then_some(state.master_volume),
        "bus" => state.bus_volume.get(&bus_letter(params)).copied(),
        _ => aimed(state, params).and_then(|n| state.input_volume.get(&n).copied()),
    }?;
    Some(crate::audio::amplitude_db(amplitude).max(-80.0))
}

pub fn audio_control_next_db(params: &ActionParams, state: &VmixState, ticks: i32, pressed: bool) -> f32 {
    let current = crate::audio::amplitude_db(volume_level(state, params));
    let current = if current.is_finite() { current } else { -80.0 };
    audio_control_next_db_from(current, params, ticks, pressed)
}

pub fn audio_control_next_db_from(current_db: f32, params: &ActionParams, ticks: i32, pressed: bool) -> f32 {
    let current = if current_db.is_finite() { current_db } else { -80.0 };
    let step = if pressed { params.audio_fine_step_db } else { params.audio_step_db };
    (current + ticks as f32 * step.max(0.05)).clamp(-80.0, 0.0)
}

pub fn audio_control_volume_command_at_db(params: &ActionParams, db: f32) -> Command {
    // vMix SetVolume uses its UI fader scale: 100 * 10^(dB / 80).
    let percent = (100.0 * 10.0_f32.powf(db.clamp(-80.0, 0.0) / 80.0)).clamp(0.0, 100.0);
    volume_command_precise(params, percent)
}

pub fn audio_control_volume_command(params: &ActionParams, state: &VmixState, ticks: i32, pressed: bool) -> Command {
    let db = audio_control_next_db(params, state, ticks, pressed);
    audio_control_volume_command_at_db(params, db)
}

pub fn audio_meter(state: &VmixState, params: &ActionParams) -> Option<[f32; 2]> {
    match params.audio_target.as_str() {
        "master" => state.master_meter,
        "bus" => state.bus_meters.get(&bus_letter(params)).copied(),
        _ => state.resolve_spec(&params.input, params.mix)
            .and_then(|input| state.input_meters.get(&input).copied()),
    }
}

pub fn audio_target_title(state: &VmixState, params: &ActionParams) -> String {
    match params.audio_target.as_str() {
        "master" => "MASTER".into(),
        "bus" => format!("BUS {}", bus_letter(params)),
        _ => state.resolve_spec(&params.input, params.mix)
            .and_then(|number| state.inputs.iter().find(|input| input.number == number).map(|input| input.short_title.clone().trim().to_string()).filter(|title| !title.is_empty())
                .or_else(|| state.inputs.iter().find(|input| input.number == number).map(|input| input.title.clone())))
            .unwrap_or_else(|| if params.input.trim().is_empty() { "INPUT".into() } else { params.input.clone() }),
    }
}

pub fn audio_status(state: &VmixState, params: &ActionParams, meter: Option<&crate::audio::Meter>, fader_active: bool) -> String {
    if meter.is_some_and(|meter| meter.clipping(crate::audio::monotonic_ms())) && params.audio_show_clip_indicator {
        return "CLIP".into();
    }
    let muted = match params.audio_target.as_str() {
        "master" => state.master_audio_known.then_some(!state.master_audio),
        "bus" => state.bus_audio.get(&bus_letter(params)).map(|on| !*on),
        _ => state.resolve_spec(&params.input, params.mix).and_then(|input| state.input_audio.get(&input).map(|on| !*on)),
    };
    if muted == Some(true) { return "MUTE".into(); }
    let solo = match params.audio_target.as_str() {
        "bus" => state.bus_solo.get(&bus_letter(params)).copied(),
        _ => state.resolve_spec(&params.input, params.mix).and_then(|input| state.input_solo.get(&input).copied()),
    };
    if solo == Some(true) { return "SOLO".into(); }
    if fader_active { return "GAIN".into(); }
    if meter.is_none() { return "N/A".into(); }
    String::new()
}

pub fn volume_level(state: &VmixState, params: &ActionParams) -> f32 {
    match params.audio_target.as_str() {
        "master" => state.master_volume,
        "bus" => state
            .bus_volume
            .get(&bus_letter(params))
            .copied()
            .unwrap_or(0.0),
        _ => aimed(state, params)
            .and_then(|input| state.input_volume.get(&input).copied())
            .unwrap_or(0.0),
    }
}

pub fn fader_to_amplitude(fader: f32) -> f32 {
    fader.clamp(0.0, 1.0).powf(4.0)
}

fn dial_step(kind: ActionKind, params: &ActionParams) -> f32 {
    if params.step > 0.0 && (params.step - 1.0).abs() > f32::EPSILON {
        return params.step;
    }
    match kind {
        ActionKind::Rate if is_slow(params) => 0.05,
        ActionKind::Rate => 0.1,
        ActionKind::ReplaySpeed => 0.01,
        ActionKind::Position => 1000.0,
        _ => {
            if params.step > 0.0 {
                params.step
            } else {
                1.0
            }
        }
    }
}

fn adjust_range(current: f32, ticks: i32, step: f32, min: f32, max: f32) -> f32 {
    let step = if step <= 0.0 { 1.0 } else { step };
    (current + ticks as f32 * step).clamp(min, max)
}

fn is_slow(params: &ActionParams) -> bool {
    params.rate_mode.eq_ignore_ascii_case("slow")
}

fn rate_min(params: &ActionParams) -> f32 {
    if is_slow(params) {
        0.0
    } else {
        0.1
    }
}

fn rate_max(params: &ActionParams) -> f32 {
    if is_slow(params) {
        1.0
    } else {
        4.0
    }
}

fn headphones_level(state: &VmixState, params: &ActionParams) -> f32 {
    if params.audio_target == "input" && !params.input.trim().is_empty() {
        state
            .resolve_spec(&params.input, params.mix)
            .and_then(|input| state.input_headphones.get(&input).copied())
            .unwrap_or(state.master_headphones)
    } else {
        state.master_headphones
    }
}

fn mixer_channel(params: &ActionParams) -> u8 {
    params
        .index
        .trim()
        .parse::<u8>()
        .ok()
        .filter(|n| (1..=16).contains(n))
        .unwrap_or(1)
}

fn gain_level(state: &VmixState, params: &ActionParams) -> Option<f32> {
    aimed(state, params).and_then(|input| state.input_gain.get(&input).copied())
}

fn rate_level(state: &VmixState, params: &ActionParams) -> Option<f32> {
    aimed(state, params).and_then(|input| state.input_rate.get(&input).copied())
}

fn replay_speed_level(state: &VmixState, params: &ActionParams) -> Option<f32> {
    match params.channel.trim().to_ascii_lowercase().as_str() {
        "b" => state.replay_speed_b.or(state.replay_speed),
        "c" => state.replay_speed_c.or(state.replay_speed),
        "d" => state.replay_speed_d.or(state.replay_speed),
        _ => state.replay_speed_a.or(state.replay_speed),
    }
}

fn position_level(state: &VmixState, params: &ActionParams) -> (u64, u64) {
    let Some(input) = aimed(state, params) else {
        return (0, 0);
    };
    (
        state.input_position.get(&input).copied().unwrap_or(0),
        state.input_duration.get(&input).copied().unwrap_or(0),
    )
}

fn format_timestamp(ms: u64) -> String {
    let total = ms / 1000;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

pub fn headphones_command(_params: &ActionParams, percent: u8) -> Command {
    Command::Function {
        name: "SetHeadphonesVolume".into(),
        query: Some(format!("Value={percent}")),
    }
}

pub fn mixer_command(params: &ActionParams, percent: u8) -> Command {
    let value = percent.to_string();
    let name = if params.mixer_mode.eq_ignore_ascii_case("channel") {
        format!("SetVolumeChannelMixer{}", mixer_channel(params))
    } else {
        format!("SetVolumeBusMixer{}", bus_letter(params))
    };
    let input = command_input(params.input.trim());
    Command::Function {
        name,
        query: Some(join_query(&[
            ("Value", value.as_str()),
            ("Input", input.as_str()),
        ]))
        .filter(|query| !query.is_empty()),
    }
}

pub fn gain_command(params: &ActionParams, db: f32) -> Command {
    let value = format_number(db);
    let input = command_input(params.input.trim());
    Command::Function {
        name: "SetGain".into(),
        query: Some(join_query(&[
            ("Value", value.as_str()),
            ("Input", input.as_str()),
        ]))
        .filter(|query| !query.is_empty()),
    }
}

pub fn rate_command(params: &ActionParams, rate: f32) -> Command {
    let value = format_number(rate);
    let name = if is_slow(params) {
        "SetRateSlowMotion"
    } else {
        "SetRate"
    };
    let input = command_input(params.input.trim());
    Command::Function {
        name: name.into(),
        query: Some(join_query(&[
            ("Value", value.as_str()),
            ("Input", input.as_str()),
        ]))
        .filter(|query| !query.is_empty()),
    }
}

pub fn replay_speed_command(params: &ActionParams, speed: f32) -> Command {
    let value = format_number(speed);
    let channel = replay_channel(params);
    Command::Function {
        name: "ReplayChangeSpeed".into(),
        query: Some(join_query(&[
            ("Value", value.as_str()),
            ("Channel", channel.as_str()),
        ]))
        .filter(|query| !query.is_empty()),
    }
}

/// vMix Input values. Preview is `0` and Program is `-1`, matching the shortcut API.
fn command_input(spec: &str) -> String {
    let spec = spec.trim();
    match spec.to_ascii_lowercase().as_str() {
        "0" | "preview" => "0".into(),
        "-1" | "active" | "program" => "-1".into(),
        _ => spec.to_string(),
    }
}

fn replay_channel(params: &ActionParams) -> String {
    let channel = params.channel.trim();
    if channel.is_empty() {
        "A".into()
    } else {
        channel.to_ascii_uppercase()
    }
}

pub fn position_command(params: &ActionParams, ms: u64) -> Command {
    let value = ms.to_string();
    let input = command_input(params.input.trim());
    Command::Function {
        name: "SetPosition".into(),
        query: Some(join_query(&[
            ("Value", value.as_str()),
            ("Input", input.as_str()),
        ]))
        .filter(|query| !query.is_empty()),
    }
}

fn replay_speed_percent(speed: f32) -> String {
    format!("{}%", (speed * 100.0).round() as i32)
}

fn format_number(value: f32) -> String {
    if (value - value.round()).abs() < 0.001 {
        format!("{}", value.round() as i32)
    } else {
        format!("{value:.2}")
    }
}

fn needs_mix(kind: ActionKind) -> bool {
    matches!(
        kind,
        ActionKind::Program | ActionKind::Preview | ActionKind::Tally | ActionKind::Overlay
    )
}

fn flag(on: bool) -> SegmentState {
    if on {
        SegmentState::Active
    } else {
        SegmentState::Inactive
    }
}

fn aimed(state: &VmixState, params: &ActionParams) -> Option<u16> {
    state.resolve_spec(&params.input, params.mix)
}

fn play_title(params: &ActionParams, state: &VmixState) -> String {
    let (position, duration) = position_level(state, params);
    if duration > 0 {
        format_timestamp(duration.saturating_sub(position))
    } else {
        aimed(state, params)
            .map(|number| number.to_string())
            .unwrap_or_else(|| params.input.clone())
    }
}

fn program_function(params: &ActionParams) -> String {
    let main = params.mix == 0;
    match params.program_mode.as_str() {
        "cut" => "Cut".into(),
        "activeInput" => "ActiveInput".into(),
        _ if main => "CutDirect".into(),
        _ => "Cut".into(),
    }
}

fn lit_input(current: Option<u16>, state: &VmixState, spec: &str, mix: u8) -> SegmentState {
    let Some(wanted) = state.resolve_spec(spec, mix) else {
        return SegmentState::Inactive;
    };
    if current == Some(wanted) {
        SegmentState::Active
    } else {
        SegmentState::Inactive
    }
}

fn audible(state: &VmixState, params: &ActionParams) -> Option<bool> {
    match params.audio_target.as_str() {
        "master" => Some(state.master_audio),
        "bus" => state.bus_audio.get(&bus_letter(params)).copied(),
        _ => {
            let input = aimed(state, params)?;
            state.input_audio.get(&input).copied()
        }
    }
}

fn solo_on(state: &VmixState, params: &ActionParams) -> bool {
    if params.audio_target == "bus" {
        return state
            .bus_solo
            .get(&bus_letter(params))
            .copied()
            .unwrap_or(false);
    }
    aimed(state, params)
        .and_then(|input| state.input_solo.get(&input).copied())
        .unwrap_or(false)
}

fn bus_send_on(state: &VmixState, params: &ActionParams) -> bool {
    let Some(input) = aimed(state, params) else {
        return false;
    };
    let bus = bus_letter(params);
    if bus == 'M' {
        return state
            .input_master_audio
            .get(&input)
            .copied()
            .unwrap_or(false);
    }
    state.input_bus.get(&(input, bus)).copied().unwrap_or(false)
}

fn bus_letter(params: &ActionParams) -> char {
    params
        .bus
        .chars()
        .find(|char| char.is_ascii_alphabetic())
        .map(|char| char.to_ascii_uppercase())
        .filter(|char| matches!(char, 'A'..='G' | 'M'))
        .unwrap_or('A')
}

fn transition_function(params: &ActionParams) -> String {
    let effect = params.effect.trim();
    if effect.is_empty() {
        "Cut".into()
    } else {
        effect.to_string()
    }
}

fn overlay_function(params: &ActionParams) -> String {
    let channel = params.overlay.clamp(1, 8);
    match params.overlay_mode.as_str() {
        "alloff" => "OverlayInputAllOff".into(),
        "in" => format!("OverlayInput{channel}In"),
        "out" => format!("OverlayInput{channel}Out"),
        "off" => format!("OverlayInput{channel}Off"),
        "zoom" => format!("OverlayInput{channel}Zoom"),
        "last" => format!("OverlayInput{channel}Last"),
        "preview" => format!("PreviewOverlayInput{channel}"),
        _ => format!("OverlayInput{channel}"),
    }
}

fn replay_function(params: &ActionParams) -> String {
    match params.replay_action.as_str() {
        "pause" => "ReplayPause".into(),
        "markin" => "ReplayMarkIn".into(),
        "markout" => "ReplayMarkOut".into(),
        "markinout" => "ReplayMarkInOut".into(),
        "startstop" => "ReplayStartStopRecording".into(),
        "next" => "ReplaySelectNextEvent".into(),
        "previous" => "ReplaySelectPreviousEvent".into(),
        "channel" => format!("ReplaySelectChannel{}", replay_channel(params)),
        _ => "ReplayPlayPause".into(),
    }
}

fn mute_function(params: &ActionParams) -> String {
    match params.audio_target.as_str() {
        "master" => "MasterAudio".into(),
        "bus" => format!("Bus{}Audio", bus_letter(params)),
        _ => "Audio".into(),
    }
}

fn solo_function(params: &ActionParams) -> String {
    if params.audio_target == "bus" {
        format!("Bus{}Solo", bus_letter(params))
    } else {
        "Solo".into()
    }
}

fn list_function(params: &ActionParams) -> String {
    match params.list_action.as_str() {
        "previous" => "PreviousItem".into(),
        "select" => "SelectIndex".into(),
        _ => "NextItem".into(),
    }
}

fn loop_function(params: &ActionParams) -> String {
    match params.command_mode.as_str() {
        "on" => "LoopOn".into(),
        "off" => "LoopOff".into(),
        _ => "Loop".into(),
    }
}

fn playlist_function(params: &ActionParams) -> String {
    match params.command_mode.as_str() {
        "stop" => "StopPlayList".into(),
        "next" => "NextPlayListEntry".into(),
        "previous" => "PreviousPlayListEntry".into(),
        _ => "StartPlayList".into(),
    }
}

fn snapshot_function(params: &ActionParams) -> String {
    if params.command_mode == "input" {
        "SnapshotInput".into()
    } else {
        "Snapshot".into()
    }
}

fn countdown_function(params: &ActionParams) -> String {
    match params.command_mode.as_str() {
        "stop" => "StopCountdown".into(),
        "pause" => "PauseCountdown".into(),
        "suspend" => "SuspendCountdown".into(),
        _ => "StartCountdown".into(),
    }
}

fn browser_function(params: &ActionParams) -> String {
    match params.command_mode.as_str() {
        "back" => "BrowserBack".into(),
        "forward" => "BrowserForward".into(),
        "navigate" => "BrowserNavigate".into(),
        _ => "BrowserReload".into(),
    }
}

fn script_function(params: &ActionParams) -> String {
    match params.command_mode.as_str() {
        "stop" => "ScriptStop".into(),
        "stopall" => "ScriptStopAll".into(),
        _ => "ScriptStart".into(),
    }
}

fn preset_function(params: &ActionParams) -> String {
    match params.command_mode.as_str() {
        "open" => "OpenPreset".into(),
        "save" => "SavePreset".into(),
        _ => "LastPreset".into(),
    }
}

fn preview_step_function(params: &ActionParams) -> String {
    if params.command_mode == "previous" {
        "PreviewInputPrevious".into()
    } else {
        "PreviewInputNext".into()
    }
}

fn ptz_function(params: &ActionParams) -> String {
    match params.command_mode.as_str() {
        "zoomin" => "PTZZoomIn".into(),
        "zoomout" => "PTZZoomOut".into(),
        "zoomstop" => "PTZZoomStop".into(),
        "up" => "PTZMoveUp".into(),
        "down" => "PTZMoveDown".into(),
        "left" => "PTZMoveLeft".into(),
        "right" => "PTZMoveRight".into(),
        "stop" => "PTZMoveStop".into(),
        "focus" => "PTZFocusAuto".into(),
        _ => "PTZHome".into(),
    }
}

fn camera_number(params: &ActionParams) -> u8 {
    params.index.trim().parse::<u8>().unwrap_or(1).clamp(1, 8)
}

fn replay_camera_function(params: &ActionParams) -> String {
    let camera = camera_number(params);
    match params.channel.trim().to_ascii_lowercase().as_str() {
        "a" | "b" | "c" | "d" => format!(
            "Replay{}Camera{camera}",
            params.channel.trim().chars().next().unwrap_or('A').to_ascii_uppercase()
        ),
        _ => format!("ReplayCamera{camera}"),
    }
}

fn audio_auto_function(params: &ActionParams) -> String {
    match params.command_mode.as_str() {
        "on" => "AudioAutoOn".into(),
        "off" => "AudioAutoOff".into(),
        _ => "AudioAuto".into(),
    }
}

fn data_source_function(params: &ActionParams) -> String {
    match params.command_mode.as_str() {
        "previous" => "DataSourcePreviousRow".into(),
        "playpause" => "DataSourcePlayPause".into(),
        _ => "DataSourceNextRow".into(),
    }
}

fn title_function(params: &ActionParams) -> String {
    match params.title_action.as_str() {
        "setimage" => "SetImage".into(),
        "visible" => "SetTextVisibleOn".into(),
        _ => "SetText".into(),
    }
}

fn query_for(kind: ActionKind, params: &ActionParams) -> Option<String> {
    let input_owned = command_input(params.input.trim());
    let input = input_owned.as_str();
    let mix = tcp_mix_value(params.mix).map(|value| value.to_string());
    let query = match kind {
        ActionKind::Program | ActionKind::Preview | ActionKind::Tally => {
            join_query(&[("Input", input), ("Mix", mix.as_deref().unwrap_or(""))])
        }
        ActionKind::Transition => {
            if is_transition_button(&params.effect) {
                String::new()
            } else {
                join_query(&[
                    ("Input", input),
                    ("Mix", mix.as_deref().unwrap_or("")),
                    ("Duration", params.duration_ms.trim()),
                ])
            }
        }
        ActionKind::Overlay => match params.overlay_mode.as_str() {
            "alloff" | "out" | "off" | "zoom" => String::new(),
            "last" => join_query(&[("Mix", mix.as_deref().unwrap_or(""))]),
            "preview" => join_query(&[("Input", input)]),
            _ => join_query(&[("Input", input), ("Mix", mix.as_deref().unwrap_or(""))]),
        },
        ActionKind::Mute | ActionKind::Play => {
            if params.audio_target == "input" || kind == ActionKind::Play {
                join_query(&[("Input", input)])
            } else {
                String::new()
            }
        }
        ActionKind::Solo => {
            if params.audio_target == "bus" {
                String::new()
            } else {
                join_query(&[("Input", input)])
            }
        }
        ActionKind::BusSend => {
            join_query(&[("Value", &bus_letter(params).to_string()), ("Input", input)])
        }
        ActionKind::List => match params.list_action.as_str() {
            "select" => join_query(&[("Value", params.index.trim()), ("Input", input)]),
            _ => join_query(&[("Input", input)]),
        },
        ActionKind::Title => {
            let mut parts = Vec::new();
            if params.title_action != "visible" && !params.value.is_empty() {
                parts.push(format!("Value={}", encode(params.value.trim())));
            }
            if !input.is_empty() {
                parts.push(format!("Input={input}"));
            }
            if !params.selected_name.trim().is_empty() {
                parts.push(format!(
                    "SelectedName={}",
                    encode(params.selected_name.trim())
                ));
            }
            parts.join("&")
        }
        ActionKind::Shortcut => shortcut_parts(params)
            .and_then(|(_, query)| query)
            .unwrap_or_default(),
        ActionKind::Loop | ActionKind::Restart | ActionKind::QuickPlay | ActionKind::Go | ActionKind::AudioAuto => {
            join_query(&[("Input", input)])
        }
        ActionKind::Snapshot => {
            let value = encode(params.value.trim());
            if params.command_mode == "input" {
                join_query(&[("Input", input), ("Value", value.as_ref())])
            } else {
                join_query(&[("Value", value.as_ref())])
            }
        }
        ActionKind::Countdown => {
            let selected = encode(params.selected_name.trim());
            join_query(&[("Input", input), ("SelectedName", selected.as_ref())])
        }
        ActionKind::Browser => {
            let value = encode(params.value.trim());
            join_query(&[("Input", input), ("Value", value.as_ref())])
        }
        ActionKind::Script | ActionKind::Preset | ActionKind::DataSource => {
            let value = encode(params.value.trim());
            join_query(&[("Value", value.as_ref())])
        }
        ActionKind::Ptz => join_query(&[("Input", input)]),
        ActionKind::Replay => {
            if params.replay_action == "channel" || params.replay_action == "startstop" {
                String::new()
            } else {
                let channel = replay_channel(params);
                join_query(&[("Channel", channel.as_str())])
            }
        }
        _ => String::new(),
    };
    if query.is_empty() {
        None
    } else {
        Some(query)
    }
}

fn shortcut_name(params: &ActionParams) -> String {
    shortcut_parts(params)
        .map(|(name, _)| name)
        .unwrap_or_default()
}

/// A shortcut is one query string, the same shape as the vMix web API:
/// `Function=SetText&Input=1&Value=hello world`.
/// Older settings that stored the name and fields separately still send.
fn shortcut_parts(params: &ActionParams) -> Option<(String, Option<String>)> {
    let line = params.function_name.trim();
    if shortcut_line_is_complete(line) {
        let (name, query) = split_shortcut_line(line)?;
        if name.is_empty() {
            return None;
        }
        return Some((name, if query.is_empty() { None } else { Some(query) }));
    }
    if line.is_empty() {
        return None;
    }
    let query = shortcut_query(params);
    Some((
        line.to_string(),
        if query.is_empty() { None } else { Some(query) },
    ))
}

fn shortcut_line_is_complete(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("function=")
        || lower.starts_with("function ")
        || line.contains('&')
        || line.contains('?')
}

fn split_shortcut_line(line: &str) -> Option<(String, String)> {
    let body = query_body(line.trim());
    let body = strip_function_word(body);
    let (head, tail) = split_shortcut_head(body);
    let mut name = String::new();
    let mut pairs = Vec::new();
    take_shortcut_piece(&mut name, &mut pairs, head);
    for piece in tail.split('&') {
        take_shortcut_piece(&mut name, &mut pairs, piece);
    }
    if name.is_empty() {
        return None;
    }
    let query = pairs
        .into_iter()
        .filter(|(key, _)| !key.is_empty())
        .map(|(key, value)| format!("{key}={}", encode_shortcut_value(&value)))
        .collect::<Vec<_>>()
        .join("&");
    Some((name, query))
}

fn query_body(line: &str) -> &str {
    if line.contains("://") {
        return line.split_once('?').map(|(_, query)| query).unwrap_or("");
    }
    line.trim_start_matches('?')
}

fn strip_function_word(body: &str) -> &str {
    let rest = body.trim();
    let prefix = "function ";
    if rest.len() >= prefix.len() && rest[..prefix.len()].eq_ignore_ascii_case(prefix) {
        rest[prefix.len()..].trim()
    } else {
        rest
    }
}

fn split_shortcut_head(body: &str) -> (&str, &str) {
    if let Some((head, tail)) = body.split_once('&') {
        return (head, tail);
    }
    if let Some((head, tail)) = body.split_once('?') {
        return (head, tail);
    }
    if let Some((head, tail)) = body.split_once(char::is_whitespace) {
        if !head.contains('=') {
            return (head.trim(), tail.trim());
        }
    }
    (body.trim(), "")
}

fn take_shortcut_piece(name: &mut String, pairs: &mut Vec<(String, String)>, piece: &str) {
    let piece = piece.trim();
    if piece.is_empty() {
        return;
    }
    match piece.split_once('=') {
        Some((key, value)) if key.eq_ignore_ascii_case("Function") => {
            if name.is_empty() {
                *name = value.trim().to_string();
            }
        }
        Some((key, value)) => pairs.push((key.trim().to_string(), value.trim().to_string())),
        None if name.is_empty() => *name = piece.to_string(),
        None => {}
    }
}

fn encode_shortcut_value(value: &str) -> String {
    let decoded = urlencoding::decode(value).unwrap_or(std::borrow::Cow::Borrowed(value));
    encode(decoded.as_ref()).into_owned()
}

fn shortcut_query(params: &ActionParams) -> String {
    fields_query(
        params.input.trim(),
        params.value.trim(),
        params.channel.trim(),
        params.mix,
        params.duration_ms.trim(),
        params.selected_name.trim(),
        params.extra.trim(),
    )
}

fn fields_query(
    input: &str,
    value: &str,
    channel: &str,
    mix: u8,
    duration: &str,
    selected_name: &str,
    extra: &str,
) -> String {
    let mix = tcp_mix_value(mix).map(|value| value.to_string());
    let encoded_value = encode(value).into_owned();
    let encoded_selected = encode(selected_name).into_owned();
    let input = command_input(input);
    let mut query = join_query(&[
        ("Input", input.as_str()),
        ("Value", encoded_value.as_str()),
        ("Channel", channel),
        ("Mix", mix.as_deref().unwrap_or("")),
        ("Duration", duration),
        ("SelectedName", encoded_selected.as_str()),
    ]);
    let extra = extra.trim().trim_start_matches('&');
    if !extra.is_empty() {
        if !query.is_empty() {
            query.push('&');
        }
        query.push_str(extra);
    }
    query
}

fn is_transition_button(effect: &str) -> bool {
    let effect = effect.trim();
    let Some(rest) = effect.strip_prefix("Transition") else {
        return false;
    };
    matches!(rest.parse::<u8>(), Ok(1..=4))
}

fn join_query(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&")
}

/// Names the feedback path should watch. Exposed for tests.
pub fn watched_program_activator(mix: u8) -> String {
    acts_program_name(mix)
}

pub fn watched_preview_activator(mix: u8) -> String {
    acts_preview_name(mix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vmix_pool::VmixState;

    fn loaded() -> VmixState {
        let mut state = VmixState::default();
        state.program.insert(0, 1);
        state.preview.insert(0, 2);
        state.program.insert(2, 2);
        state.mixes_present.insert(0);
        state.mixes_present.insert(2);
        state.input_audio.insert(1, true);
        state
    }

    #[test]
    fn mix_two_sends_mix_equals_one_and_watches_input_mix_two() {
        let params = ActionParams {
            input: "1".into(),
            mix: 2,
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Program, &params).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "Cut");
        assert_eq!(query.as_deref(), Some("Input=1&Mix=1"));
        assert_eq!(watched_program_activator(2), "InputMix2");
        assert_eq!(watched_program_activator(0), "Input");
        assert_eq!(watched_program_activator(16), "InputMix16");
        let mix16 = ActionParams {
            input: "1".into(),
            mix: 16,
            ..ActionParams::default()
        };
        let Command::Function { query, .. } = command_for(ActionKind::Program, &mix16).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(query.as_deref(), Some("Input=1&Mix=15"));
    }

    #[test]
    fn tally_shows_program_preview_and_both_and_selects_preview_on_press() {
        let mut state = loaded();
        let program = ActionParams {
            input: "1".into(),
            ..ActionParams::default()
        };
        let preview = ActionParams {
            input: "2".into(),
            ..ActionParams::default()
        };
        let other = ActionParams {
            input: "3".into(),
            ..ActionParams::default()
        };

        assert_eq!(
            segment_for(ActionKind::Tally, &program, &state, true),
            SegmentState::Program
        );
        assert_eq!(
            segment_for(ActionKind::Tally, &preview, &state, true),
            SegmentState::Preview
        );
        assert_eq!(
            segment_for(ActionKind::Tally, &other, &state, true),
            SegmentState::Inactive
        );

        state.preview.insert(0, 1);
        assert_eq!(
            segment_for(ActionKind::Tally, &program, &state, true),
            SegmentState::ProgramAndPreview
        );

        let Command::Function { name, query } = command_for(ActionKind::Tally, &program).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "PreviewInput");
        assert_eq!(query.as_deref(), Some("Input=1"));
        assert!(event_affects(ActionKind::Tally, "Input"));
        assert!(event_affects(ActionKind::Tally, "InputPreview"));
        assert!(event_affects(ActionKind::Tally, "InputPreviewMix2"));
    }

    #[test]
    fn overlay_eight_lights_only_for_the_matching_input() {
        let mut state = loaded();
        state.overlays.insert(8, 4);
        let matched = ActionParams {
            overlay: 8,
            input: "4".into(),
            ..ActionParams::default()
        };
        let other = ActionParams {
            overlay: 8,
            input: "1".into(),
            ..ActionParams::default()
        };
        assert_eq!(
            segment_for(ActionKind::Overlay, &matched, &state, true),
            SegmentState::Program
        );
        assert_eq!(
            segment_for(ActionKind::Overlay, &other, &state, true),
            SegmentState::Intermediate
        );
        assert_eq!(
            segment_for(ActionKind::Overlay, &matched, &state, false),
            SegmentState::Unavailable
        );
    }

    #[test]
    fn script_key_can_monitor_input_loop_without_changing_its_action() {
        let mut state = loaded();
        let mut params = ActionParams {
            feedback_kind: "loop".into(),
            feedback_input: "3".into(),
            ..ActionParams::default()
        };
        state.input_loop.insert(3, true);
        assert_eq!(feedback_spec(ActionKind::Script, &params).0, ActionKind::Loop);
        assert_eq!(evaluate_feedback(ActionKind::Script, &params, &state, true), SegmentState::Active);
        state.input_loop.insert(3, false);
        assert_eq!(evaluate_feedback(ActionKind::Script, &params, &state, true), SegmentState::Inactive);
        params.feedback_rules.push(crate::contracts::FeedbackRule {
            kind: "loop".into(), input: "4".into(), when: "active".into(), ..Default::default()
        });
        state.input_loop.insert(4, true);
        assert_eq!(evaluate_feedback(ActionKind::Script, &params, &state, true), SegmentState::Active);
        assert_eq!(evaluate_feedback(ActionKind::Script, &params, &state, false), SegmentState::Unavailable);
    }

    #[test]
    fn overlay_preview_and_priority_feedback() {
        let mut state = loaded();
        state.overlays.clear();
        state.preview_overlays.insert(1, 4);
        state.recording = true;
        let mut params = ActionParams { input: "4".into(), overlay: 1, ..ActionParams::default() };
        assert_eq!(segment_for(ActionKind::Overlay, &params, &state, true), SegmentState::Preview);
        params.feedback_rules = vec![
            crate::contracts::FeedbackRule { kind: "recording".into(), when: "active".into(), ..Default::default() },
            crate::contracts::FeedbackRule { kind: "overlay".into(), input: "4".into(), overlay: 1, when: "preview".into(), ..Default::default() },
        ];
        assert_eq!(evaluate_feedback(ActionKind::Overlay, &params, &state, true), SegmentState::Active);
        params.feedback_rules.swap(0, 1);
        assert_eq!(evaluate_feedback(ActionKind::Overlay, &params, &state, true), SegmentState::Preview);
        assert_eq!(evaluate_feedback(ActionKind::Overlay, &params, &state, false), SegmentState::Unavailable);
    }

    #[test]
    fn overlay_all_off_is_global_and_reports_occupancy() {
        let mut state = loaded();
        let params = ActionParams { overlay_mode: "alloff".into(), input: "4".into(), mix: 16, ..ActionParams::default() };
        let Command::Function { name, query } = command_for(ActionKind::Overlay, &params).unwrap() else { panic!("expected function"); };
        assert_eq!(name, "OverlayInputAllOff");
        assert_eq!(query, None);
        state.overlays.clear();
        assert_eq!(segment_for(ActionKind::Overlay, &params, &state, true), SegmentState::Inactive);
        state.overlays.insert(8, 4);
        assert_eq!(segment_for(ActionKind::Overlay, &params, &state, true), SegmentState::Program);
        assert_eq!(segment_for(ActionKind::Overlay, &params, &state, false), SegmentState::Unavailable);
    }

    #[test]
    fn overlay_input_required_only_for_source_functions() {
        let mut params = ActionParams::default();
        assert!(command_for(ActionKind::Overlay, &params).is_none());
        params.overlay_mode = "off".into();
        assert!(command_for(ActionKind::Overlay, &params).is_some());
    }

    #[test]
    fn mute_is_the_inverse_of_input_audio() {
        let mut state = loaded();
        let params = ActionParams {
            input: "1".into(),
            audio_target: "input".into(),
            ..ActionParams::default()
        };
        state.input_audio.insert(1, true);
        assert_eq!(
            segment_for(ActionKind::Mute, &params, &state, true),
            SegmentState::Inactive
        );
        state.input_audio.insert(1, false);
        assert_eq!(
            segment_for(ActionKind::Mute, &params, &state, true),
            SegmentState::Active
        );
    }

    #[test]
    fn shortcut_encodes_spaces_and_keeps_the_function_name() {
        let params = ActionParams {
            function_name: "SetText".into(),
            input: "1".into(),
            value: "hello world".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Shortcut, &params).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "SetText");
        assert_eq!(query.as_deref(), Some("Input=1&Value=hello%20world"));
        let pasted = ActionParams {
            function_name:
                "http://127.0.0.1:8088/api/?Function=SetText&Input=1&Value=hello%20world&Mix=1"
                    .into(),
            input: "9".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Shortcut, &pasted).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "SetText");
        assert_eq!(query.as_deref(), Some("Input=1&Value=hello%20world&Mix=1"));
        assert_eq!(shortcut_name(&pasted), "SetText");
    }

    #[test]
    fn volume_round_trips_between_acts_fraction_and_percent() {
        assert_eq!(level_to_percent(0.0625), 50);
        assert_eq!(level_to_percent(6.25), 50);
        assert_eq!(level_to_percent(0.0), 0);
        assert_eq!(level_to_percent(1.0), 100);
        assert_eq!(adjusted_percent(0.0625, 3, 1.0), 53);
        let params = ActionParams {
            input: "1".into(),
            audio_target: "input".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = volume_command(&params, 50) else {
            panic!("function");
        };
        assert_eq!(name, "SetVolume");
        assert_eq!(query.as_deref(), Some("Value=50&Input=1"));
    }

    #[test]
    fn missing_aux_mix_is_unavailable() {
        let state = loaded();
        let params = ActionParams {
            input: "1".into(),
            mix: 3,
            ..ActionParams::default()
        };
        assert_eq!(
            segment_for(ActionKind::Program, &params, &state, true),
            SegmentState::Unavailable
        );
    }

    #[test]
    fn jog_command_uses_step_and_defaults_channel_to_a() {
        let params = ActionParams {
            step: 2.0,
            channel: "A".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = jog_command(&params, -3) else {
            panic!("function");
        };
        assert_eq!(name, "ReplayJumpFrames");
        assert_eq!(query.as_deref(), Some("Value=-6&Channel=A"));
        let no_channel = ActionParams {
            step: 1.0,
            ..ActionParams::default()
        };
        let Command::Function { query, .. } = jog_command(&no_channel, 4) else {
            panic!("function");
        };
        assert_eq!(query.as_deref(), Some("Value=4&Channel=A"));
        let Command::Function { query, .. } = jog_press_command(&no_channel) else {
            panic!("function");
        };
        assert_eq!(query.as_deref(), Some("Channel=A"));
        let Command::Function { name, query } = jog_press_command(&params) else {
            panic!("function");
        };
        assert_eq!(name, "ReplayPlayPause");
        assert_eq!(query.as_deref(), Some("Channel=A"));
    }

    #[test]
    fn volume_and_replay_jog_watch_audio_and_playing_events() {
        assert!(event_affects(ActionKind::Volume, "InputVolume"));
        assert!(event_affects(ActionKind::Volume, "InputAudio"));
        assert!(event_affects(ActionKind::Volume, "MasterAudio"));
        assert!(event_affects(ActionKind::Volume, "BusAAudio"));
        assert!(!event_affects(ActionKind::Volume, "InputBusAAudio"));
        assert!(event_affects(ActionKind::ReplayJog, "ReplayPlaying"));
        assert!(!event_affects(ActionKind::ReplayJog, "Input"));
        assert!(event_affects(ActionKind::Headphones, "MasterHeadphones"));
        assert!(event_affects(ActionKind::Position, "InputPlaying"));
        assert!(!event_affects(ActionKind::Gain, "InputVolume"));
        assert_eq!(
            dial_level(ActionKind::Mixer, &ActionParams::default(), &loaded()),
            None
        );
    }

    #[test]
    fn new_dials_send_official_shortcut_ranges() {
        let input = ActionParams {
            input: "2".into(),
            bus: "M".into(),
            mixer_mode: "bus".into(),
            index: "4".into(),
            channel: "B".into(),
            rate_mode: "slow".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = gain_command(&input, 6.0) else {
            panic!("function");
        };
        assert_eq!(name, "SetGain");
        assert_eq!(query.as_deref(), Some("Value=6&Input=2"));
        let Command::Function { name, query } = headphones_command(&input, 40) else {
            panic!("function");
        };
        assert_eq!(name, "SetHeadphonesVolume");
        assert_eq!(query.as_deref(), Some("Value=40"));
        let Command::Function { name, query } = mixer_command(&input, 80) else {
            panic!("function");
        };
        assert_eq!(name, "SetVolumeBusMixerM");
        assert_eq!(query.as_deref(), Some("Value=80&Input=2"));
        let channel = ActionParams {
            mixer_mode: "channel".into(),
            index: "12".into(),
            input: "3".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = mixer_command(&channel, 25) else {
            panic!("function");
        };
        assert_eq!(name, "SetVolumeChannelMixer12");
        assert_eq!(query.as_deref(), Some("Value=25&Input=3"));
        let Command::Function { name, query } = rate_command(&input, 0.5) else {
            panic!("function");
        };
        assert_eq!(name, "SetRateSlowMotion");
        assert_eq!(query.as_deref(), Some("Value=0.50&Input=2"));
        let Command::Function { name, query } = replay_speed_command(&input, 2.0) else {
            panic!("function");
        };
        assert_eq!(name, "ReplayChangeSpeed");
        assert_eq!(query.as_deref(), Some("Value=2&Channel=B"));
        let Command::Function { name, query } = position_command(&input, 15000) else {
            panic!("function");
        };
        assert_eq!(name, "SetPosition");
        assert_eq!(query.as_deref(), Some("Value=15000&Input=2"));
        assert_eq!(format_timestamp(15000), "00:15");
        assert_eq!(format_timestamp(3_661_000), "1:01:01");
        let empty_channel = ActionParams::default();
        let Command::Function { query, .. } = replay_speed_command(&empty_channel, 1.1) else {
            panic!("function");
        };
        assert_eq!(query.as_deref(), Some("Value=1.10&Channel=A"));
        let speed = ActionParams {
            channel: "A".into(),
            step: 0.1,
            ..ActionParams::default()
        };
        let Command::Function { name, query } =
            rotate_command(ActionKind::ReplaySpeed, &speed, &loaded(), 1).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "ReplayChangeSpeed");
        assert_eq!(query.as_deref(), Some("Value=0.10&Channel=A"));
        let Command::Function { query, .. } =
            rotate_command(ActionKind::ReplaySpeed, &speed, &loaded(), -2).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(query.as_deref(), Some("Value=-0.20&Channel=A"));
        let default_step = ActionParams {
            channel: "A".into(),
            ..ActionParams::default()
        };
        let Command::Function { query, .. } =
            rotate_command(ActionKind::ReplaySpeed, &default_step, &loaded(), 1).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(query.as_deref(), Some("Value=0.01&Channel=A"));
        assert_eq!(replay_speed_percent(1.0), "100%");
        assert_eq!(replay_speed_percent(0.25), "25%");
        assert_eq!(replay_speed_percent(2.0), "200%");
    }

    #[test]
    fn program_uses_cut_direct_on_main_and_cut_on_other_mixes() {
        let main = ActionParams {
            input: "3".into(),
            mix: 0,
            ..ActionParams::default()
        };
        let Command::Function { name, .. } = command_for(ActionKind::Program, &main).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "CutDirect");
        let aux = ActionParams {
            input: "3".into(),
            mix: 2,
            program_mode: "cutDirect".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Program, &aux).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "Cut");
        assert_eq!(query.as_deref(), Some("Input=3&Mix=1"));
        let active = ActionParams {
            input: "3".into(),
            program_mode: "activeInput".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, .. } = command_for(ActionKind::Program, &active).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "ActiveInput");
    }

    #[test]
    fn raw_function_drops_the_function_word() {
        let params = ActionParams {
            raw: "FUNCTION Play&Input=XXX".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Raw, &params).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "Play");
        assert_eq!(query.as_deref(), Some("Input=XXX"));
        let plain = ActionParams {
            raw: "Play&Input=XXX".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Raw, &plain).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "Play");
        assert_eq!(query.as_deref(), Some("Input=XXX"));
        let release = ActionParams {
            raw_release: "FUNCTION ReplayPlay&Channel=C".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } =
            key_release_command(ActionKind::Raw, &release).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "ReplayPlay");
        assert_eq!(query.as_deref(), Some("Channel=C"));
    }

    #[test]
    fn direct_actions_use_the_companion_functions() {
        let input = ActionParams {
            input: "3".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Loop, &input).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "Loop");
        assert_eq!(query.as_deref(), Some("Input=3"));
        let on = ActionParams {
            command_mode: "on".into(),
            ..input.clone()
        };
        let Command::Function { name, .. } = command_for(ActionKind::Loop, &on).unwrap() else {
            panic!("function");
        };
        assert_eq!(name, "LoopOn");

        let start = ActionParams::default();
        let Command::Function { name, query } = command_for(ActionKind::Playlist, &start).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "StartPlayList");
        assert!(query.is_none());
        let next = ActionParams {
            command_mode: "next".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, .. } = command_for(ActionKind::Playlist, &next).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "NextPlayListEntry");

        let shot = ActionParams {
            command_mode: "input".into(),
            input: "2".into(),
            value: "shot {0}.jpg".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Snapshot, &shot).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "SnapshotInput");
        assert_eq!(query.as_deref(), Some("Input=2&Value=shot%20%7B0%7D.jpg"));

        let camera = ActionParams {
            channel: "b".into(),
            index: "3".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, .. } = command_for(ActionKind::ReplayCamera, &camera).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "ReplayBCamera3");

        let home = ActionParams {
            input: "1".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Ptz, &home).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "PTZHome");
        assert_eq!(query.as_deref(), Some("Input=1"));

        let script = ActionParams {
            value: "Lower Third".into(),
            ..ActionParams::default()
        };
        let Command::Function { name, query } = command_for(ActionKind::Script, &script).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "ScriptStart");
        assert_eq!(query.as_deref(), Some("Value=Lower%20Third"));

        let mut state = loaded();
        state.input_loop.insert(3, true);
        state.playlist = true;
        assert_eq!(
            segment_for(ActionKind::Loop, &input, &state, true),
            SegmentState::Active
        );
        assert_eq!(
            segment_for(ActionKind::Playlist, &start, &state, true),
            SegmentState::Active
        );
    }

    #[test]
    fn play_title_is_remaining_time_when_duration_is_known() {
        let mut state = loaded();
        state.input_position.insert(1, 15_000);
        state.input_duration.insert(1, 60_000);
        let params = ActionParams {
            input: "1".into(),
            ..ActionParams::default()
        };
        assert_eq!(title_for(ActionKind::Play, &params, &state), "00:45");
        let missing = ActionParams {
            input: "9".into(),
            ..ActionParams::default()
        };
        assert_eq!(title_for(ActionKind::Play, &missing, &state), "9");
    }

    #[test]
    fn release_and_rotate_use_custom_functions() {
        let release = ShortcutCall {
            function_name: "ReplayMarkOut".into(),
            channel: "A".into(),
            ..ShortcutCall::default()
        };
        let Command::Function { name, query } = release_command(&release).unwrap() else {
            panic!("function");
        };
        assert_eq!(name, "ReplayMarkOut");
        assert_eq!(query.as_deref(), Some("Channel=A"));
        assert!(release_command(&ShortcutCall::default()).is_none());

        let params = ActionParams {
            raw_rotate_up: "ReplaySelectNextEvent".into(),
            raw_rotate_down: "ReplayChangeSpeed&Channel=A".into(),
            raw_push: "FUNCTION ReplayPlay".into(),
            raw_touch: "ReplayJumpToSelectedInPoint&Channel=A".into(),
            ..ActionParams::default()
        };
        let up = rotate_commands(ActionKind::RawDial, &params, &loaded(), 3);
        assert_eq!(up.len(), 3);
        let down = rotate_commands(ActionKind::RawDial, &params, &loaded(), -2);
        assert_eq!(down.len(), 1);
        let Command::Function { name, query } = &down[0] else {
            panic!("function");
        };
        assert_eq!(name, "ReplayChangeSpeed");
        assert_eq!(query.as_deref(), Some("Channel=A&Value=-2"));
        let Command::Function { name, .. } = press_command(ActionKind::RawDial, &params).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "ReplayPlay");
        let Command::Function { name, query } = touch_command(ActionKind::RawDial, &params, false).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(name, "ReplayJumpToSelectedInPoint");
        assert_eq!(query.as_deref(), Some("Channel=A"));
        assert!(rotate_commands(ActionKind::ReplayJog, &params, &loaded(), 3).len() == 1);
    }

    #[test]
    fn special_input_tokens_follow_the_live_slot() {
        let mut state = loaded();
        state.dynamic[0] = "2".into();
        state.input_playing.insert(1, true);
        let active = ActionParams {
            input: "Active".into(),
            ..ActionParams::default()
        };
        assert_eq!(
            segment_for(ActionKind::Play, &active, &state, true),
            SegmentState::Active
        );
        let preview = ActionParams {
            input: "Preview".into(),
            ..ActionParams::default()
        };
        assert_eq!(
            segment_for(ActionKind::Preview, &preview, &state, true),
            SegmentState::Active
        );
        let dynamic = ActionParams {
            input: "Dynamic1".into(),
            ..ActionParams::default()
        };
        assert_eq!(title_for(ActionKind::Program, &dynamic, &state), "2");
        let Command::Function { query, .. } =
            command_for(ActionKind::Preview, &preview).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(query.as_deref(), Some("Input=0"));
        let Command::Function { query, .. } = command_for(ActionKind::Program, &active).unwrap()
        else {
            panic!("function");
        };
        assert_eq!(query.as_deref(), Some("Input=-1"));
    }

    fn fade_params() -> ActionParams {
        ActionParams {
            input: "1".into(),
            fade_in_ms: 1500,
            fade_out_ms: 500,
            target_volume: 70,
            stop_after_fade_out: true,
            start_before_fade_in: true,
            ..ActionParams::default()
        }
    }

    /// Renders each step as `FUNCTION name query` or `wait Nms` so the order is easy to read.
    fn describe(steps: &[FadeStep]) -> Vec<String> {
        steps
            .iter()
            .map(|step| match step {
                FadeStep::Send(Command::Function { name, query }) => {
                    format!("{name} {}", query.clone().unwrap_or_default())
                }
                FadeStep::Send(Command::Raw(raw)) => format!("raw {raw}"),
                FadeStep::Wait(duration) => format!("wait {}", duration.as_millis()),
            })
            .collect()
    }

    #[test]
    fn fade_out_ramps_to_zero_then_pauses_after_the_duration() {
        let steps = audio_fade_steps(&fade_params(), true);
        assert_eq!(
            describe(&steps),
            vec![
                "SetVolumeFade Value=0,500&Input=1",
                "wait 500",
                "Pause Input=1",
                "SetPosition Value=0&Input=1",
            ]
        );
    }

    #[test]
    fn fade_out_without_stop_leaves_the_source_playing_at_zero() {
        let params = ActionParams {
            stop_after_fade_out: false,
            ..fade_params()
        };
        assert_eq!(
            describe(&audio_fade_steps(&params, true)),
            vec!["SetVolumeFade Value=0,500&Input=1", "wait 500"]
        );
    }

    #[test]
    fn fade_in_plays_sets_zero_then_ramps_to_the_target() {
        assert_eq!(
            describe(&audio_fade_steps(&fade_params(), false)),
            vec![
                "Play Input=1",
                "SetVolume Value=0&Input=1",
                "SetVolumeFade Value=70,1500&Input=1",
                "wait 1500",
            ]
        );
    }

    #[test]
    fn fade_in_without_start_only_moves_the_volume() {
        let params = ActionParams {
            start_before_fade_in: false,
            ..fade_params()
        };
        assert_eq!(
            describe(&audio_fade_steps(&params, false)),
            vec![
                "SetVolume Value=0&Input=1",
                "SetVolumeFade Value=70,1500&Input=1",
                "wait 1500",
            ]
        );
    }

    #[test]
    fn fade_durations_and_target_are_clamped() {
        let params = ActionParams {
            fade_in_ms: u32::MAX,
            fade_out_ms: u32::MAX,
            target_volume: 250,
            ..fade_params()
        };
        let fade_in = describe(&audio_fade_steps(&params, false));
        assert_eq!(fade_in[2], format!("SetVolumeFade Value=100,{MAX_FADE_MS}&Input=1"));
        let fade_out = describe(&audio_fade_steps(&params, true));
        assert_eq!(fade_out[0], format!("SetVolumeFade Value=0,{MAX_FADE_MS}&Input=1"));
    }

    #[test]
    fn playing_comes_from_the_xml_running_state_and_ignores_acts() {
        let mut state = loaded();
        let params = fade_params();
        assert_eq!(audio_fade_playing(&state, &params), Some(false));
        state.input_transport.insert(1, "Running".into());
        assert_eq!(audio_fade_playing(&state, &params), Some(true));
        // ACTS-based playing is a separate map and must not drive this action.
        state.input_transport.clear();
        state.input_playing.insert(1, true);
        assert_eq!(audio_fade_playing(&state, &params), Some(false));
        let unresolved = ActionParams {
            input: String::new(),
            ..fade_params()
        };
        assert_eq!(audio_fade_playing(&state, &unresolved), None);
    }

    #[test]
    fn audio_fade_button_is_lit_while_playing_and_titled_by_next_action() {
        let mut state = loaded();
        let params = fade_params();
        state.input_transport.insert(1, "Running".into());
        assert_eq!(
            segment_for(ActionKind::AudioFade, &params, &state, true),
            SegmentState::Active
        );
        assert_eq!(title_for(ActionKind::AudioFade, &params, &state), "Fade Out");
        state.input_transport.insert(1, "Paused".into());
        assert_eq!(
            segment_for(ActionKind::AudioFade, &params, &state, true),
            SegmentState::Inactive
        );
        assert_eq!(title_for(ActionKind::AudioFade, &params, &state), "Fade In");
        assert_eq!(
            segment_for(ActionKind::AudioFade, &params, &state, false),
            SegmentState::Unavailable
        );
    }

    #[test]
    fn audio_fade_shows_clip_time_left_when_the_duration_is_known() {
        let mut state = loaded();
        let params = fade_params();
        state.input_transport.insert(1, "Running".into());
        state.input_duration.insert(1, 60_000);
        state.input_position.insert(1, 15_000);
        assert_eq!(title_for(ActionKind::AudioFade, &params, &state), "00:45");
        // Fade direction is only the fallback when the clip length is unknown.
        state.input_duration.remove(&1);
        assert_eq!(title_for(ActionKind::AudioFade, &params, &state), "Fade Out");
    }

    #[test]
    fn play_restart_restarts_a_playing_clip_and_fades_it_back_in() {
        let params = ActionParams {
            fade_mode: "playRestart".into(),
            ..fade_params()
        };
        assert_eq!(
            describe(&audio_fade_steps(&params, true)),
            vec![
                "Restart Input=1",
                "SetVolume Value=0&Input=1",
                "SetVolumeFade Value=70,1500&Input=1",
                "wait 1500",
            ]
        );
        // Stopped: the usual fade in, with Play first.
        assert_eq!(
            describe(&audio_fade_steps(&params, false)),
            describe(&audio_fade_steps(&fade_params(), false))
        );
    }

    #[test]
    fn loop_stop_turns_loop_on_before_a_fade_in_and_stops_as_usual() {
        let params = ActionParams {
            fade_mode: "loopStop".into(),
            ..fade_params()
        };
        assert_eq!(
            describe(&audio_fade_steps(&params, false)),
            vec![
                "LoopOn Input=1",
                "Play Input=1",
                "SetVolume Value=0&Input=1",
                "SetVolumeFade Value=70,1500&Input=1",
                "wait 1500",
            ]
        );
        assert_eq!(
            describe(&audio_fade_steps(&params, true)),
            describe(&audio_fade_steps(&fade_params(), true))
        );
    }

    #[test]
    fn audio_fade_is_a_sequence_not_a_single_command() {
        assert!(command_for(ActionKind::AudioFade, &fade_params()).is_none());
    }
}


#[cfg(test)]
mod audio_control_encoder_tests {
    use super::*;
    use vmix_pool::VmixState;

    #[test]
    fn audio_control_steps_are_decibels_and_press_uses_fine_step() {
        let mut state = VmixState::default();
        state.master_volume = 0.0625; // vMix fader 50%, equivalent to -24.08 dB.
        let mut params = ActionParams::default();
        params.audio_target = "master".into();
        let baseline = crate::audio::amplitude_db(state.master_volume);
        let coarse = audio_control_next_db(&params, &state, 1, false);
        let fine = audio_control_next_db(&params, &state, 1, true);
        assert!((coarse - (baseline + 1.0)).abs() < 0.001);
        assert!((fine - (baseline + 0.5)).abs() < 0.001);
        assert_eq!(audio_control_next_db(&params, &state, -1000, false), -80.0);
    }

    #[test]
    fn audio_control_master_volume_command_uses_integer_api_value_and_reduces_fader() {
        let mut state = VmixState::default();
        state.master_volume = 0.0625; // UI fader 50%.
        let mut params = ActionParams::default();
        params.audio_target = "master".into();
        let command = audio_control_volume_command(&params, &state, -1, false);
        match command {
            Command::Function { name, query } => {
                assert_eq!(name, "SetMasterVolume");
                assert_eq!(query.as_deref(), Some("Value=49"));
            }
            _ => panic!("expected SetMasterVolume"),
        }
    }

    #[test]
    fn audio_control_bus_volume_command_uses_integer_api_value() {
        let mut state = VmixState::default();
        state.bus_volume.insert('B', 0.0625); // UI fader 50%.
        let mut params = ActionParams::default();
        params.audio_target = "bus".into();
        params.bus = "B".into();
        let command = audio_control_volume_command(&params, &state, -1, false);
        match command {
            Command::Function { name, query } => {
                assert_eq!(name, "SetBusBVolume");
                assert_eq!(query.as_deref(), Some("Value=49"));
            }
            _ => panic!("expected SetBusBVolume"),
        }
    }
}


#[cfg(test)]
mod audio_status_known_state_tests {
    use super::*;
    use vmix_pool::VmixState;

    #[test]
    fn unknown_master_audio_state_is_not_reported_as_muted() {
        let mut state = VmixState::default();
        state.master_meter = Some([0.2, 0.2]);
        let mut params = ActionParams::default();
        params.audio_target = "master".into();
        assert_eq!(audio_status(&state, &params, None, false), "N/A");
        assert_eq!(audio_status(&state, &params, Some(&crate::audio::Meter::default()), false), "");
        state.master_audio_known = true;
        assert_eq!(audio_status(&state, &params, Some(&crate::audio::Meter::default()), false), "MUTE");
        state.master_audio = true;
        assert_eq!(audio_status(&state, &params, Some(&crate::audio::Meter::default()), false), "");
    }
}


#[cfg(test)]
mod audio_control_encoder_accumulation_tests {
    use super::*;

    #[test]
    fn rapid_encoder_ticks_accumulate_from_the_pending_fader_value() {
        let params = ActionParams::default();
        let first = audio_control_next_db_from(-20.0, &params, 1, false);
        let second = audio_control_next_db_from(first, &params, 1, false);
        let fine = audio_control_next_db_from(second, &params, 1, true);
        assert!((first - -19.0).abs() < 0.001);
        assert!((second - -18.0).abs() < 0.001);
        assert!((fine - -17.5).abs() < 0.001);
    }

    #[test]
    fn audio_control_clamps_at_vmix_fader_limits() {
        let params = ActionParams::default();
        assert_eq!(audio_control_next_db_from(-79.5, &params, -5, false), -80.0);
        assert_eq!(audio_control_next_db_from(-0.5, &params, 5, false), 0.0);
    }
}

/** Execution predicates are stricter than display feedback: unknown is not false. */
pub fn execution_predicate(rule: &crate::contracts::FeedbackRule, state: &VmixState) -> Option<bool> {
    if rule.kind.is_empty() { return Some(true); }
    let input = || {
        let n = state.resolve_spec(&rule.input, rule.mix)?;
        state.inputs.iter().any(|i| i.number == n).then_some(n)
    };
    let result = match rule.kind.as_str() {
        "tally" => {
            if !state.mix_available(rule.mix) { return None; }
            let n = input()?;
            let pgm = *state.program.get(&rule.mix)? == n;
            let pvw = *state.preview.get(&rule.mix)? == n;
            match (pgm,pvw) {
                (true,true) => SegmentState::ProgramAndPreview,
                (true,false) => SegmentState::Program,
                (false,true) => SegmentState::Preview,
                _ => SegmentState::Inactive,
            }
        }
        "overlay" => {
            if rule.mix != 0 || !(1..=8).contains(&rule.overlay) { return None; }
            let wanted = if rule.input.trim().is_empty() { None } else { Some(input()?) };
            let pgm = state.overlays.get(&rule.overlay).copied();
            let pvw = state.preview_overlays.get(&rule.overlay).copied();
            let matches = |current: Option<u16>| current.is_some() && (wanted.is_none() || current == wanted);
            match (matches(pgm), matches(pvw)) {
                (true,true) => SegmentState::ProgramAndPreview,
                (true,false) => SegmentState::Program,
                (false,true) => SegmentState::Preview,
                _ if pgm.is_some() || pvw.is_some() => SegmentState::Intermediate,
                _ => SegmentState::Inactive,
            }
        }
        "recording" => flag(state.recording),
        "streaming" => flag(state.streaming),
        "external" => flag(state.external),
        "fadetoblack" => flag(state.fade_to_black),
        "play" => {
            let n = input()?;
            let value = state.input_transport.get(&n)?;
            if value.eq_ignore_ascii_case("running") { SegmentState::Active }
            else if ["paused","stopped","completed"].iter().any(|v| value.eq_ignore_ascii_case(v)) { SegmentState::Inactive }
            else { return None; }
        }
        "loop" => flag(*state.input_loop.get(&input()?)?),
        "mute" => flag(!*state.input_audio.get(&input()?)?),
        _ => return None,
    };
    Some(match rule.when.as_str() {
        "" | "active" => matches!(result, SegmentState::Active | SegmentState::Program | SegmentState::Preview | SegmentState::ProgramAndPreview),
        "inactive" => result == SegmentState::Inactive,
        "program" => matches!(result, SegmentState::Program | SegmentState::ProgramAndPreview),
        "preview" => matches!(result, SegmentState::Preview | SegmentState::ProgramAndPreview),
        "both" => result == SegmentState::ProgramAndPreview,
        "occupied" => matches!(result, SegmentState::Intermediate | SegmentState::Program | SegmentState::Preview | SegmentState::ProgramAndPreview),
        _ => return None,
    })
}

#[cfg(test)]
mod execution_tests {
    use super::*;
    use crate::contracts::FeedbackRule;
    #[test]
    fn unknown_input_never_matches_inactive() {
        let state = VmixState::default();
        let rule = FeedbackRule { kind:"mute".into(), input:"99".into(), when:"inactive".into(), ..Default::default() };
        assert_eq!(execution_predicate(&rule, &state), None);
    }
    #[test]
    fn recording_and_overlay_conditions() {
        let mut state = VmixState::default();
        let rule = FeedbackRule { kind:"recording".into(), when:"inactive".into(), ..Default::default() };
        assert_eq!(execution_predicate(&rule, &state), Some(true));
        state.recording = true;
        assert_eq!(execution_predicate(&rule, &state), Some(false));
        let overlay = FeedbackRule { kind:"overlay".into(), overlay:1, when:"occupied".into(), ..Default::default() };
        state.overlays.insert(1, 2);
        assert_eq!(execution_predicate(&overlay, &state), Some(true));
    }
}
