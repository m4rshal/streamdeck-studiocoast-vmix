use base64::engine::general_purpose::STANDARD;
use base64::Engine;

use crate::kind::ActionKind;
use crate::contracts::Appearance;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentState {
    Active,
    Program,
    Preview,
    ProgramAndPreview,
    Inactive,
    Intermediate,
    Neutral,
    Unavailable,
}

#[derive(Clone, Debug)]
pub struct Segment {
    pub label: String,
    pub color: String,
    pub state: SegmentState,
}

pub fn hardware_state(states: impl IntoIterator<Item = SegmentState>) -> i32 {
    let mut any = false;
    let mut all_active = true;
    for state in states {
        any = true;
        if !matches!(
            state,
            SegmentState::Active
                | SegmentState::Program
                | SegmentState::Preview
                | SegmentState::ProgramAndPreview
        ) {
            all_active = false;
        }
    }
    if any && all_active {
        0
    } else {
        1
    }
}

pub fn key_image(kind: ActionKind, segments: &[Segment], foreground: &str, appearance: &Appearance) -> String {
    let foreground = safe_color(foreground, "#f4f7fb");
    let strip = if segments.len() <= 6 { 22.0 } else { 10.0 };
    let width = 144.0 / segments.len().max(1) as f32;
    let mut backgrounds = String::new();
    let mut labels = String::new();
    let style = appearance.style.as_str();
    for (index, segment) in segments.iter().enumerate() {
        let x = width * index as f32;
        let color = appearance_color(kind, segment, appearance);
        let (y, height) = if style == "full" { (0.0, 144.0) } else { (144.0 - strip, strip) };
        if style == "border" {
            backgrounds.push_str(&format!(r#"<rect x="{x}" y="0" width="{width}" height="144" fill="none" stroke="{color}" stroke-width="10"/>"#));
        } else {
            backgrounds.push_str(&format!(r#"<rect x="{x}" y="{y}" width="{width}" height="{height}" fill="{color}"/>"#));
        }
        if segment.state == SegmentState::Unavailable {
            backgrounds.push_str(&format!(r#"<rect x="{x}" y="{y}" width="{width}" height="{height}" fill="url(#hatch)"/>"#));
        }
        if appearance.show_instance_label && segments.len() > 1 && segments.len() <= 6 {
            let label = escape(&initial(&segment.label));
            let tx = x + width / 2.0;
            labels.push_str(&format!(r#"<text x="{tx}" y="138" text-anchor="middle" font-size="12" font-family="sans-serif" font-weight="700" fill="{foreground}">{label}</text>"#));
        }
    }
    let icon = match appearance.icon_source.as_str() {
        "none" => "",
        "dynamic" => dynamic_icon(kind, segments),
        _ => icon_path(kind),
    };
    let size = f32::from(appearance.icon_size.clamp(24, 96));
    let scale = size / 64.0;
    let x = (144.0 - size) / 2.0;
    let center = match appearance.icon_position.as_str() { "top" => 44.0, "bottom" => 82.0, _ => 60.0 };
    let y = center - size / 2.0;
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144" viewBox="0 0 144 144"><defs><pattern id="hatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><line x1="0" y1="0" x2="0" y2="6" stroke="#111" stroke-width="2"/></pattern><clipPath id="key"><rect width="144" height="144" rx="18"/></clipPath></defs><rect width="144" height="144" rx="18" fill="#1b1f27"/><g clip-path="url(#key)">{backgrounds}<g fill="none" stroke="{foreground}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" transform="translate({x} {y}) scale({scale})">{icon}</g>{labels}</g></svg>"##);
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg.as_bytes()))
}

fn safe_color<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    if value.len() == 7 && value.starts_with('#') && value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit) { value } else { fallback }
}

fn appearance_color(kind: ActionKind, segment: &Segment, appearance: &Appearance) -> String {
    let (value, fallback) = match (kind, segment.state) {
        (_, SegmentState::Program) | (ActionKind::Program, SegmentState::Active) => (&appearance.pgm_color, "#e23b3b"),
        (_, SegmentState::Preview) | (ActionKind::Preview, SegmentState::Active) => (&appearance.pvw_color, "#3cbe6c"),
        (_, SegmentState::ProgramAndPreview) => (&appearance.both_color, "#a66cff"),
        (_, SegmentState::Inactive) => (&appearance.idle_color, "#2a3140"),
        _ => return safe_color(&fill_for(segment), "#2a3140").to_string(),
    };
    safe_color(value, fallback).to_string()
}

fn dynamic_icon(kind: ActionKind, segments: &[Segment]) -> &'static str {
    // A single icon must not misrepresent mixed target states.
    let Some(first) = segments.first() else { return icon_path(kind); };
    if !segments.iter().all(|s| s.state == first.state) { return icon_path(kind); }
    match (kind, first.state) {
        (ActionKind::Tally, SegmentState::Program) => icon_path(ActionKind::Program),
        (ActionKind::Tally, SegmentState::Preview) => icon_path(ActionKind::Preview),
        (ActionKind::Recording | ActionKind::Streaming, SegmentState::Active) => r#"<rect x="16" y="16" width="32" height="32" rx="3"/>"#,
        (ActionKind::Play, SegmentState::Active) => r#"<path d="M22 16v32M42 16v32"/>"#,
        (ActionKind::Mute, SegmentState::Inactive) => icon_path(ActionKind::Volume),
        (ActionKind::Overlay, SegmentState::Active | SegmentState::Program) => r#"<rect x="8" y="18" width="48" height="34" rx="4"/><rect x="31" y="12" width="25" height="22" rx="2"/><path d="M36 23l5 5 9-10"/>"#,
        _ => icon_path(kind),
    }
}

pub fn bar_color(kind: ActionKind, active_color: &str, state: SegmentState, instance: &str) -> String {
    match (kind, state) {
        (ActionKind::Tally, SegmentState::Program) => "#e23b3b".into(),
        (ActionKind::Tally, SegmentState::Preview) => "#3cbe6c".into(),
        (ActionKind::Tally, SegmentState::ProgramAndPreview) => "#a66cff".into(),
        (_, state) if state != SegmentState::Active => instance.to_string(),
        (ActionKind::Overlay, SegmentState::Active) if active_color.trim().is_empty() => "#e23b3b".into(),
        (ActionKind::Program, SegmentState::Active) => "#e23b3b".into(),
        (ActionKind::Preview, SegmentState::Active) => "#3cbe6c".into(),
        _ => {
            let custom = active_color.trim();
            if custom.is_empty() {
                instance.to_string()
            } else {
                custom.to_string()
            }
        }
    }
}

pub fn key_face_token(segments: &[Segment], title: &str, foreground: &str) -> String {
    let mut token = String::from(foreground);
    token.push('|');
    token.push_str(title);
    for segment in segments {
        token.push('|');
        token.push_str(&segment.label);
        token.push(':');
        token.push_str(&segment.color);
        token.push(':');
        token.push_str(match segment.state {
            SegmentState::Active => "a",
            SegmentState::Program => "p",
            SegmentState::Preview => "v",
            SegmentState::ProgramAndPreview => "b",
            SegmentState::Inactive => "i",
            SegmentState::Intermediate => "m",
            SegmentState::Neutral => "n",
            SegmentState::Unavailable => "u",
        });
    }
    token
}

fn fill_for(segment: &Segment) -> String {
    match segment.state {
        SegmentState::Active
        | SegmentState::Program
        | SegmentState::Preview
        | SegmentState::ProgramAndPreview
        | SegmentState::Neutral => segment.color.clone(),
        SegmentState::Inactive => "#2a3140".into(),
        SegmentState::Intermediate => "#d08a2f".into(),
        SegmentState::Unavailable => "#3a241f".into(),
    }
}

fn initial(label: &str) -> String {
    label
        .chars()
        .find(|char| !char.is_whitespace())
        .map(|char| char.to_uppercase().to_string())
        .unwrap_or_else(|| "?".into())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn icon_path(kind: ActionKind) -> &'static str {
    match kind {
        ActionKind::Program => r#"<rect x="8" y="12" width="48" height="34" rx="4"/><path d="M24 54h16M32 46v8"/><circle cx="46" cy="22" r="3" />"#,
        ActionKind::Preview => r#"<rect x="8" y="12" width="48" height="40" rx="4"/><path d="M16 32q16-20 32 0-16 20-32 0z"/><circle cx="32" cy="32" r="4"/>"#,
        ActionKind::Tally => {
            r#"<rect x="8" y="12" width="48" height="40" rx="4"/><path d="M18 25h28M18 39h28"/>"#
        }
        ActionKind::Transition => r#"<rect x="6" y="15" width="20" height="34" rx="3"/><rect x="38" y="15" width="20" height="34" rx="3"/><path d="M23 32h18m-6-6 6 6-6 6"/>"#,
        ActionKind::FadeToBlack => r#"<rect x="8" y="14" width="48" height="36" rx="4"/><path d="M13 45l20-26M24 45l20-26M35 45l16-21"/>"#,
        ActionKind::Overlay => {
            r#"<rect x="8" y="20" width="28" height="20"/><rect x="28" y="12" width="28" height="20"/>"#
        }
        ActionKind::Recording => r#"<circle cx="32" cy="32" r="20"/><circle cx="32" cy="32" r="9"/>"#,
        ActionKind::Streaming => r#"<circle cx="32" cy="32" r="4"/><path d="M21 21a16 16 0 0 0 0 22M43 21a16 16 0 0 1 0 22M12 12a28 28 0 0 0 0 40M52 12a28 28 0 0 1 0 40"/>"#,
        ActionKind::External => r#"<rect x="8" y="18" width="34" height="34" rx="3"/><path d="M29 35l24-24M38 11h15v15"/>"#,
        ActionKind::MultiCorder => {
            r#"<rect x="8" y="16" width="18" height="14"/><rect x="30" y="16" width="18" height="14"/><rect x="8" y="34" width="18" height="14"/><rect x="30" y="34" width="18" height="14"/>"#
        }
        ActionKind::Fullscreen => r#"<path d="M12 24V12h12M52 12v12M52 40v12H40M12 40v12h12"/>"#,
        ActionKind::Replay => r#"<path d="M16 32a16 16 0 1 0 4-10M16 14v10h10"/>"#,
        ActionKind::Mute => r#"<path d="M16 24h10l14-10v36L26 40H16zM46 24l12 16M58 24L46 40"/>"#,
        ActionKind::Solo => r#"<path d="M10 43V31a22 22 0 0 1 44 0v12M10 34h9v17h-9zM45 34h9v17h-9z"/><path d="M29 28h8l-10 8h8"/>"#,
        ActionKind::BusSend => r#"<rect x="7" y="24" width="14" height="16" rx="2"/><path d="M21 32h13V16h10M34 32v16h10M39 11l5 5-5 5M39 43l5 5-5 5"/>"#,
        ActionKind::Play => r#"<path d="M20 16l28 16-28 16z"/>"#,
        ActionKind::List => r#"<path d="M16 18h32M16 32h32M16 46h32"/>"#,
        ActionKind::Title => r#"<path d="M12 20h40M20 20v24M44 20v24"/>"#,
        ActionKind::Loop => r#"<path d="M20 32a12 12 0 1 0 4-8M20 18v8h8"/>"#,
        ActionKind::Playlist => r#"<path d="M8 16h29M8 29h29M8 42h20M40 34l16 10-16 10z"/>"#,
        ActionKind::Restart => r#"<path d="M16 18h8v28l20-14zM48 16v32"/>"#,
        ActionKind::QuickPlay => r#"<path d="M8 19l20 13L8 45zM32 19l20 13-20 13z"/>"#,
        ActionKind::Snapshot => {
            r#"<rect x="12" y="20" width="40" height="28" rx="4"/><circle cx="32" cy="34" r="8"/>"#
        }
        ActionKind::Go => r#"<path d="M9 32h43M37 17l15 15-15 15"/>"#,
        ActionKind::Countdown => r#"<circle cx="32" cy="32" r="16"/><path d="M32 22v12l8 6"/>"#,
        ActionKind::Browser => {
            r#"<circle cx="32" cy="32" r="16"/><path d="M16 32h32M32 16c6 6 6 26 0 32M32 16c-6 6-6 26 0 32"/>"#
        }
        ActionKind::Script => r#"<rect x="8" y="12" width="48" height="40" rx="4"/><path d="M20 25l7 7-7 7M33 39h12"/>"#,
        ActionKind::Preset => r#"<path d="M12 24h16l6 6h18v20H12z"/>"#,
        ActionKind::PreviewStep => {
            r#"<rect x="8" y="18" width="36" height="28" rx="4"/><path d="M48 24l8 8-8 8"/>"#
        }
        ActionKind::Ptz => r#"<circle cx="32" cy="32" r="10"/><path d="M32 6v12m-6-6 6-6 6 6M32 58V46m-6 6 6 6 6-6M6 32h12m-6-6-6 6 6 6M58 32H46m6-6 6 6-6 6"/>"#,
        ActionKind::ReplayCamera => r#"<rect x="8" y="20" width="32" height="26" rx="4"/><path d="M40 28l15-8v26l-15-8M19 12h16m-5-5 5 5-5 5"/>"#,
        ActionKind::AudioAuto => r#"<path d="M16 24h10l14-10v36L26 40H16zM46 22v20"/>"#,
        ActionKind::SoloAllOff => r#"<circle cx="32" cy="32" r="14"/><path d="M20 44l24-24"/>"#,
        ActionKind::DataSource => r#"<path d="M16 20h32v8H16zM16 32h32v8H16zM16 44h20"/>"#,
        ActionKind::Shortcut => r#"<path d="M16 40l12-24h8l12 24M22 32h20"/>"#,
        ActionKind::Raw | ActionKind::RawDial => {
            r#"<path d="M20 16l-10 16 10 16M44 16l10 16-10 16"/>"#
        }
        ActionKind::Volume | ActionKind::AudioControl => r#"<path d="M12 26h8l12-10v36L20 42h-8zM40 24a12 12 0 0 1 0 16"/>"#,
        ActionKind::ReplayJog => {
            r#"<path d="M16 32a16 16 0 1 0 4-10M16 14v10h10M10 52h12M42 52h12"/>"#
        }
        ActionKind::Gain => r#"<path d="M9 50h46M14 44V34M26 44V25M38 44V16M50 44V7"/>"#,
        ActionKind::Headphones => {
            r#"<path d="M16 32a16 16 0 1 1 32 0M16 32v12h8V32M40 32v12h8V32"/>"#
        }
        ActionKind::Mixer => {
            r#"<path d="M20 16v32M32 22v26M44 18v30M14 28h12M26 40h12M38 24h12"/>"#
        }
        ActionKind::AudioFade => {
            r#"<path d="M12 26h8l12-10v36L20 42h-8zM46 18v26M40 38l6 6 6-6"/>"#
        }
        ActionKind::Rate => r#"<path d="M8 44a24 24 0 0 1 48 0M32 40l15-19M12 44h40"/><circle cx="32" cy="40" r="3"/>"#,
        ActionKind::ReplaySpeed => {
            r#"<path d="M16 32a16 16 0 1 0 4-10M16 14v10h10M28 32h16l-8-8M36 32l8 8"/>"#
        }
        ActionKind::Position => r#"<path d="M8 32h48M8 25v14M56 25v14"/><rect x="26" y="17" width="12" height="30" rx="2"/>"#,
        ActionKind::CustomCountdown | ActionKind::MediaControl => r#"<circle cx="32" cy="32" r="23"/><path d="M32 15v17l12 8"/>"#,
        ActionKind::NetworkMonitor => r#"<path d="M10 18h44M10 32h44M10 46h44M18 10v44M46 10v44"/><circle cx="18" cy="18" r="3"/><circle cx="46" cy="46" r="3"/>"#,
    }
}

pub const LAYOUT_B1: &str = "$B1";
pub const LAYOUT_C1: &str = "$C1";
pub const LAYOUT_MULTI: &str = "layouts/dial-multi.json";

pub fn dial_icon(kind: ActionKind, foreground: &str) -> String {
    let path = icon_path(kind);
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 64 64"><g fill="none" stroke="{foreground}" stroke-width="5" stroke-linecap="round" stroke-linejoin="round">{path}</g></svg>"#
    );
    format!(
        "data:image/svg+xml;base64,{}",
        STANDARD.encode(svg.as_bytes())
    )
}

fn indicator(segment: Option<&Segment>, level: Option<f32>, kind: ActionKind) -> serde_json::Value {
    let connected = segment.is_some_and(|item| item.state != SegmentState::Unavailable);
    let color = segment.map(fill_for).unwrap_or_else(|| "#4c8dff".into());
    let Some(level) = level else {
        return serde_json::json!({
            "value": 0,
            "enabled": false,
            "bar_fill_c": color,
            "range": { "min": 0, "max": 100 },
        });
    };
    let value = if kind == ActionKind::ReplayJog {
        if level > 0.5 {
            100
        } else {
            0
        }
    } else {
        (level.clamp(0.0, 1.0) * 100.0).round() as i64
    };
    serde_json::json!({
        "value": value,
        "enabled": connected,
        "bar_fill_c": color,
        "range": { "min": 0, "max": 100 },
    })
}

fn value_label(kind: ActionKind, level: Option<f32>, caption: Option<&str>) -> String {
    if let Some(caption) = caption.filter(|value| !value.is_empty()) {
        return caption.to_string();
    }
    let Some(level) = level else {
        return String::new();
    };
    match kind {
        ActionKind::Volume | ActionKind::Headphones => {
            format!("{}%", (level.clamp(0.0, 1.0) * 100.0).round() as u8)
        }
        ActionKind::ReplayJog => {
            if level > 0.5 {
                "Play".into()
            } else {
                "Pause".into()
            }
        }
        ActionKind::Gain => format!("{:.1} dB", level.clamp(0.0, 1.0) * 24.0),
        ActionKind::Rate => format!("{:.2}x", level.clamp(0.0, 1.0) * 4.0),
        ActionKind::ReplaySpeed => {
            format!("{}%", (level.clamp(0.0, 1.0) * 400.0).round() as i32)
        }
        ActionKind::Position => format!("{}%", (level.clamp(0.0, 1.0) * 100.0).round() as u8),
        _ => String::new(),
    }
}

fn dial_title(kind: ActionKind, segment: Option<&Segment>) -> String {
    match kind {
        ActionKind::Volume => segment
            .map(|item| item.label.clone())
            .unwrap_or_else(|| "Volume".into()),
        ActionKind::ReplayJog => "Replay".into(),
        ActionKind::Gain => "Gain".into(),
        ActionKind::Headphones => "HP".into(),
        ActionKind::Mixer => "Mixer".into(),
        ActionKind::Rate => "Rate".into(),
        ActionKind::ReplaySpeed => "Speed".into(),
        ActionKind::Position => "Pos".into(),
        ActionKind::RawDial => "Raw".into(),
        _ => String::new(),
    }
}

/// Layout id and `setFeedback` payload for Stream Deck+ encoders.
pub fn audio_feedback(
    title: &str,
    status: &str,
    meter: Option<&crate::audio::Meter>,
    fader_db: Option<f32>,
    show_peak: bool,
    show_status: bool,
) -> (String, serde_json::Value) {
    let title = escape(title);
    let status = escape(status);
    let status_color = match status.as_str() {
        "MUTE" | "CLIP" | "OFFLINE" => "#ff4141",
        "SOLO" => "#e4ce38",
        "AFV" | "GAIN" => "#4c9dff",
        "N/A" => "#aab3be",
        _ => "#101215",
    };
    let (value, unit) = if let Some(db) = fader_db {
        (format!("{db:.1}"), "dB")
    } else if let Some(meter) = meter {
        if meter.live.is_finite() { (format!("{:.1}", meter.live), "dBFS") } else { ("−∞".into(), "dBFS") }
    } else {
        ("—".into(), "dBFS")
    };
    let mut bars = String::new();
    for (index, label) in ["L", "R"].iter().enumerate() {
        let y = 65.0 + index as f32 * 16.0;
        bars.push_str(&format!(r##"<text x="8" y="{}" font-size="10" fill="#aab3be">{label}</text><rect x="21" y="{y}" width="171" height="10" rx="1" fill="#30353a"/>"##, y + 9.0));
        let level = meter.map(|m| m.level[index]).unwrap_or(-60.0).clamp(-60.0, 0.0);
        let bands = [(-60.0, -36.0, "#166534"), (-36.0, -12.0, "#37ce76"), (-12.0, -6.0, "#e4ce38"), (-6.0, -1.0, "#ed9438"), (-1.0, 0.0, "#ff4141")];
        for (low, high, color) in bands {
            let end = level.min(high);
            if end > low {
                let x = 21.0 + (low + 60.0) / 60.0 * 171.0;
                let width = (end - low) / 60.0 * 171.0;
                bars.push_str(&format!(r##"<rect x="{x:.2}" y="{y}" width="{width:.2}" height="10" fill="{color}"/>"##));
            }
        }
        if show_peak {
            if let Some(meter) = meter {
                let peak = meter.peak[index];
                if peak.is_finite() && peak > -60.0 {
                    let x = 21.0 + (peak.clamp(-60.0, 0.0) + 60.0) / 60.0 * 171.0;
                    bars.push_str(&format!(r##"<rect x="{x:.2}" y="{}" width="2" height="12" fill="#ffffff"/>"##, y - 1.0));
                }
            }
        }
    }
    let status_text = if show_status && !status.is_empty() {
        format!(r#"<text x="192" y="16" text-anchor="end" font-size="11" font-weight="700" fill="{status_color}">{status}</text>"#)
    } else { String::new() };
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100" viewBox="0 0 200 100"><rect width="200" height="100" fill="#101215"/><text x="8" y="17" font-family="sans-serif" font-size="15" fill="#ffffff">{title}</text>{status_text}<text x="128" y="53" text-anchor="end" font-family="sans-serif" font-size="36" font-weight="600" fill="#ffffff">{value}</text><text x="136" y="51" font-family="sans-serif" font-size="14" fill="#aab3be">{unit}</text>{bars}</svg>"##);
    (
        "layouts/audio-control.json".into(),
        serde_json::json!({
            "full-canvas": format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg.as_bytes()))
        }),
    )
}

/// Limit labels before XML escaping, keeping room for the link status.
fn short_network_name(name: &str, max_units: usize) -> String {
    let width = |c: char| if c.is_ascii() { 1 } else { 2 };
    if name.chars().map(width).sum::<usize>() <= max_units { return name.into(); }
    let mut used = 0;
    let mut out = String::new();
    for c in name.chars() {
        let w = width(c);
        if used + w + 2 > max_units { break; }
        out.push(c);
        used += w;
    }
    out.push('…');
    out
}

// Approximate glyph advances in pixels using a fixed-width header font.
fn network_title_width(name: &str) -> f64 {
    name.chars().map(|c| if c.is_ascii() { 7.8 } else { 13.0 }).sum()
}

fn network_title(name: &str, elapsed_ms: u64) -> String {
    let name_xml = escape(name);
    let width = network_title_width(name);
    let text = |x: f64| format!(r##"<text x="{x:.1}" y="16" font-family="monospace" font-size="13" font-weight="600" fill="#ffffff">{name_xml}</text>"##);
    if width <= 116.0 { return text(8.0); }
    let period = width + 24.0;
    let offset = (elapsed_ms as f64 * 0.024) % period;
    format!(r##"<defs><clipPath id="nic-title"><rect x="8" y="0" width="116" height="20"/></clipPath></defs><g clip-path="url(#nic-title)">{}{}</g>"##, text(8.0 - offset), text(8.0 + period - offset))
}

pub fn network_feedback(
    title: &str,
    sample: Option<&crate::network::NetworkSnapshot>,
    show_full_name: bool,
    elapsed_ms: u64,
) -> (String, serde_json::Value) {
    // Always show the selected NIC alias, independently of the detail gesture.
    let name = sample.map(|nic| nic.name.as_str()).unwrap_or(title);
    let detail = if show_full_name { escape(&short_network_name(name, 26)) } else { String::new() };
    let title = network_title(name, elapsed_ms);
    let status = match sample {
        None => "N/A".to_string(),
        Some(sample) if !sample.is_up => "OFFLINE".to_string(),
        Some(sample) if !sample.is_physical => "VIRTUAL".to_string(),
        Some(sample) => {
            let speed = sample.rx_link_speed_bps.max(sample.tx_link_speed_bps);
            if speed >= 1_000_000_000 {
                let gb = speed as f64 / 1_000_000_000.0;
                if (gb - gb.round()).abs() < 0.05 { format!("{:.0} GbE", gb) } else { format!("{gb:.1} GbE") }
            } else if speed >= 1_000_000 {
                format!("{:.0} MbE", speed as f64 / 1_000_000.0)
            } else {
                "LINK".into()
            }
        }
    };
    let status_color = if status == "OFFLINE" { "#ff4141" } else { "#aab3be" };
    let rx = sample.map(|sample| sample.rx_mbps).unwrap_or(0.0).max(0.0);
    let tx = sample.map(|sample| sample.tx_mbps).unwrap_or(0.0).max(0.0);
    let rx_link = sample.map(|sample| sample.rx_link_speed_bps as f64 / 1_000_000.0).unwrap_or(0.0);
    let tx_link = sample.map(|sample| sample.tx_link_speed_bps as f64 / 1_000_000.0).unwrap_or(0.0);
    let rx_width = if rx_link > 0.0 { (rx / rx_link * 184.0).clamp(0.0, 184.0) } else { 0.0 };
    let tx_width = if tx_link > 0.0 { (tx / tx_link * 184.0).clamp(0.0, 184.0) } else { 0.0 };
    let rx_label = format!("{rx:.1} Mbps");
    let tx_label = format!("{tx:.1} Mbps");
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100" viewBox="0 0 200 100">
<rect width="200" height="100" fill="#101215"/>
{title}
<rect x="0" y="0" width="8" height="20" fill="#101215"/>
<rect x="124" y="0" width="76" height="20" fill="#101215"/>
<text x="8" y="29" font-family="sans-serif" font-size="10" fill="#aab3be">{detail}</text>
<text x="192" y="16" text-anchor="end" font-family="sans-serif" font-size="11" font-weight="600" fill="{status_color}">{status}</text>
<text x="8" y="39" font-family="sans-serif" font-size="11" font-weight="600" fill="#00d4b8">↓ RX</text>
<text x="192" y="39" text-anchor="end" font-family="sans-serif" font-size="16" font-weight="600" fill="#ffffff">{rx_label}</text>
<rect x="8" y="44" width="184" height="7" rx="2" fill="#30353a"/>
<rect x="8" y="44" width="{rx_width:.2}" height="7" rx="2" fill="#00d4b8"/>
<text x="8" y="75" font-family="sans-serif" font-size="11" font-weight="600" fill="#9455ff">↑ TX</text>
<text x="192" y="75" text-anchor="end" font-family="sans-serif" font-size="16" font-weight="600" fill="#ffffff">{tx_label}</text>
<rect x="8" y="80" width="184" height="7" rx="2" fill="#30353a"/>
<rect x="8" y="80" width="{tx_width:.2}" height="7" rx="2" fill="#9455ff"/>
</svg>"##);
    (
        "layouts/network-monitor.json".into(),
        serde_json::json!({
            "full-canvas": format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg.as_bytes()))
        }),
    )
}

pub fn dial_feedback(
    kind: ActionKind,
    segments: &[Segment],
    levels: &[Option<f32>],
    captions: &[String],
    foreground: &str,
) -> (String, serde_json::Value) {
    let icon = dial_icon(kind, foreground);
    match segments.len() {
        0 | 1 => {
            let segment = segments.first();
            let level = levels.first().copied().flatten();
            (
                LAYOUT_B1.to_string(),
                serde_json::json!({
                    "title": dial_title(kind, segment),
                    "value": value_label(kind, level, captions.first().map(String::as_str)),
                    "icon": icon,
                    "indicator": indicator(segment, level, kind),
                }),
            )
        }
        2 => {
            let title = format!(
                "{} · {}",
                value_label(
                    kind,
                    levels.first().copied().flatten(),
                    captions.first().map(String::as_str)
                ),
                value_label(
                    kind,
                    levels.get(1).copied().flatten(),
                    captions.get(1).map(String::as_str)
                ),
            );
            (
                LAYOUT_C1.to_string(),
                serde_json::json!({
                    "title": title,
                    "icon1": icon,
                    "icon2": icon,
                    "indicator1": indicator(segments.first(), levels.first().copied().flatten(), kind),
                    "indicator2": indicator(segments.get(1), levels.get(1).copied().flatten(), kind),
                }),
            )
        }
        _ => {
            let labels: Vec<String> = segments
                .iter()
                .zip(levels.iter().copied().chain(std::iter::repeat(None)))
                .take(4)
                .enumerate()
                .map(|(index, (segment, level))| {
                    format!(
                        "{} {}",
                        initial(&segment.label),
                        value_label(kind, level, captions.get(index).map(String::as_str))
                    )
                })
                .collect();
            let mut payload = serde_json::json!({ "title": labels.join(" · ") });
            for index in 0..4 {
                payload[format!("indicator{}", index + 1)] = match segments.get(index) {
                    Some(segment) => {
                        indicator(Some(segment), levels.get(index).copied().flatten(), kind)
                    }
                    None => serde_json::json!({ "value": 0, "enabled": false }),
                };
            }
            (LAYOUT_MULTI.to_string(), payload)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_target_does_not_draw_instance_initial() {
        let segment = Segment { label: "Localhost".into(), color: "#4c8dff".into(), state: SegmentState::Neutral };
        let appearance = Appearance::default();
        let image = key_image(ActionKind::Transition, std::slice::from_ref(&segment), "#ffffff", &appearance);
        let svg = String::from_utf8(STANDARD.decode(image.split_once(',').unwrap().1).unwrap()).unwrap();
        assert!(!svg.contains("<text "));
        let image = key_image(ActionKind::Transition, &[segment.clone(), segment], "#ffffff", &appearance);
        let svg = String::from_utf8(STANDARD.decode(image.split_once(',').unwrap().1).unwrap()).unwrap();
        assert!(svg.contains("<text "));
    }

    #[test]
    fn appearance_changes_render_and_dynamic_icons_follow_state() {
        let mut segment = Segment { label: "Local".into(), color: "#4c8dff".into(), state: SegmentState::Program };
        let mut appearance = Appearance::default();
        let normal = key_image(ActionKind::Tally, std::slice::from_ref(&segment), "#ffffff", &appearance);
        appearance.style = "full".into();
        appearance.pgm_color = "#ff0000".into();
        appearance.icon_source = "dynamic".into();
        let changed = key_image(ActionKind::Tally, std::slice::from_ref(&segment), "#ffffff", &appearance);
        assert_ne!(normal, changed);
        assert_eq!(appearance_color(ActionKind::Tally, &segment, &appearance), "#ff0000");
        assert_eq!(dynamic_icon(ActionKind::Tally, std::slice::from_ref(&segment)), icon_path(ActionKind::Program));
        segment.state = SegmentState::Preview;
        assert_eq!(dynamic_icon(ActionKind::Tally, std::slice::from_ref(&segment)), icon_path(ActionKind::Preview));
        appearance.icon_source = "none".into();
        assert_ne!(changed, key_image(ActionKind::Tally, &[segment], "#ffffff", &appearance));
    }

    #[test]
    fn active_program_and_preview_ignore_the_instance_color() {
        assert_eq!(
            bar_color(ActionKind::Program, "", SegmentState::Active, "#4c8dff"),
            "#e23b3b"
        );
        assert_eq!(
            bar_color(ActionKind::Preview, "", SegmentState::Active, "#4c8dff"),
            "#3cbe6c"
        );
        assert_eq!(
            bar_color(ActionKind::Play, "#ff00aa", SegmentState::Active, "#4c8dff"),
            "#ff00aa"
        );
        assert_eq!(
            bar_color(ActionKind::Play, "", SegmentState::Active, "#4c8dff"),
            "#4c8dff"
        );
        assert_eq!(
            bar_color(ActionKind::Program, "", SegmentState::Inactive, "#4c8dff"),
            "#4c8dff"
        );
        assert_eq!(
            bar_color(ActionKind::Tally, "", SegmentState::Program, "#4c8dff"),
            "#e23b3b"
        );
        assert_eq!(
            bar_color(ActionKind::Tally, "", SegmentState::Preview, "#4c8dff"),
            "#3cbe6c"
        );
        assert_eq!(
            bar_color(ActionKind::Tally, "", SegmentState::ProgramAndPreview, "#4c8dff"),
            "#a66cff"
        );
    }

    #[test]
    fn unchanged_key_face_matches_only_the_same_drawing() {
        let segment = Segment {
            label: "Local".into(),
            color: "#e23b3b".into(),
            state: SegmentState::Active,
        };
        let first = key_face_token(std::slice::from_ref(&segment), "1", "#f4f7fb");
        let again = key_face_token(std::slice::from_ref(&segment), "1", "#f4f7fb");
        assert_eq!(first, again);
        let other = key_face_token(std::slice::from_ref(&segment), "2", "#f4f7fb");
        assert_ne!(first, other);
    }

    #[test]
    fn hardware_state_is_on_only_when_every_segment_is_active() {
        assert_eq!(
            hardware_state([SegmentState::Active, SegmentState::Active]),
            0
        );
        assert_eq!(
            hardware_state([SegmentState::Active, SegmentState::Inactive]),
            1
        );
        assert_eq!(
            hardware_state([SegmentState::Program, SegmentState::Preview]),
            0
        );
        assert_eq!(hardware_state([SegmentState::Neutral]), 1);
    }

    #[test]
    fn dial_feedback_uses_b1_items_for_one_instance() {
        let (layout, payload) = dial_feedback(
            ActionKind::Volume,
            &[Segment {
                label: "Local".into(),
                color: "#4c8dff".into(),
                state: SegmentState::Active,
            }],
            &[Some(0.53)],
            &[],
            "#f4f7fb",
        );
        assert_eq!(layout, LAYOUT_B1);
        assert_eq!(payload["title"], "Local");
        assert_eq!(payload["value"], "53%");
        let (_, speed) = dial_feedback(ActionKind::ReplaySpeed, &[], &[Some(0.25)], &[], "#f4f7fb");
        assert_eq!(speed["value"], "100%");
        assert_eq!(payload["indicator"]["value"], 53);
        assert_eq!(payload["indicator"]["enabled"], true);
        assert_eq!(payload["indicator"]["bar_fill_c"], "#4c8dff");
        assert_eq!(payload["indicator"]["range"]["min"], 0);
        assert_eq!(payload["indicator"]["range"]["max"], 100);
        assert!(payload["icon"]
            .as_str()
            .unwrap()
            .starts_with("data:image/svg+xml;base64,"));
    }

    #[test]
    fn dial_feedback_uses_c1_items_for_two_instances() {
        let (layout, payload) = dial_feedback(
            ActionKind::ReplayJog,
            &[
                Segment {
                    label: "Local".into(),
                    color: "#4c8dff".into(),
                    state: SegmentState::Active,
                },
                Segment {
                    label: "Remote".into(),
                    color: "#d08a2f".into(),
                    state: SegmentState::Inactive,
                },
            ],
            &[Some(1.0), Some(0.0)],
            &[],
            "#f4f7fb",
        );
        assert_eq!(layout, LAYOUT_C1);
        assert_eq!(payload["title"], "Play · Pause");
        assert_eq!(payload["indicator1"]["value"], 100);
        assert_eq!(payload["indicator2"]["value"], 0);
        assert_eq!(payload["indicator2"]["enabled"], true);
    }
}


#[cfg(test)]
mod encoder_render_tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;

    #[test]
    fn audio_control_uses_200_by_100_full_canvas_layout() {
        let (layout, payload) = audio_feedback("MASTER", "GAIN", None, Some(-6.0), true, true);
        assert_eq!(layout, "layouts/audio-control.json");
        let data = payload["full-canvas"].as_str().unwrap();
        let svg = String::from_utf8(STANDARD.decode(data.split_once(',').unwrap().1).unwrap()).unwrap();
        assert!(svg.contains("width=\"200\" height=\"100\""));
        assert!(svg.contains("GAIN"));
        assert!(svg.contains("-6.0"));
    }

    #[test]
    fn network_monitor_draws_independent_rx_and_tx_bars() {
        let sample = crate::network::NetworkSnapshot {
            id: "nic".into(), name: "Ethernet".into(),
            rx_link_speed_bps: 1_000_000_000, tx_link_speed_bps: 1_000_000_000,
            rx_mbps: 100.0, tx_mbps: 25.0, is_up: true, is_physical: true,
        };
        let (layout, payload) = network_feedback("NETWORK", Some(&sample), false, 0);
        assert_eq!(layout, "layouts/network-monitor.json");
        let data = payload["full-canvas"].as_str().unwrap();
        let svg = String::from_utf8(STANDARD.decode(data.split_once(',').unwrap().1).unwrap()).unwrap();
        assert!(svg.contains(">Ethernet</text>"), "NIC alias must be visible without pressing the encoder");
        assert_eq!(svg.matches("<svg ").count(), 1, "Network labels must not use nested SVG viewports");
        assert!(svg.contains(r##"<text x="8.0" y="16" font-family="monospace" font-size="13" font-weight="600" fill="#ffffff">Ethernet</text>"##));
        assert!(!svg.contains(">NETWORK</text>"));
        // Opaque header guards also work on renderers that ignore SVG clip paths.
        let guard = svg.find(r##"<rect x="124" y="0" width="76" height="20" fill="#101215"/>"##).unwrap();
        assert!(svg.find(">Ethernet</text>").unwrap() < guard);
        assert!(guard < svg.find(">1 GbE</text>").unwrap());
        assert!(svg.contains(r##"<rect x="0" y="0" width="8" height="20" fill="#101215"/>"##));
        let (_, pressed) = network_feedback("NETWORK", Some(&sample), true, 0);
        let data = pressed["full-canvas"].as_str().unwrap();
        let pressed_svg = String::from_utf8(STANDARD.decode(data.split_once(',').unwrap().1).unwrap()).unwrap();
        assert!(pressed_svg.contains(">Ethernet</text>"));
        assert!(svg.contains("100.0 Mbps"));
        assert!(svg.contains("25.0 Mbps"));
        assert!(svg.contains("#00d4b8"));
        assert!(svg.contains("#9455ff"));
    }
}


#[cfg(test)]
mod network_name_tests {
    use super::{short_network_name, network_title};
    #[test]
    fn marquee_moves_left_and_wraps_without_truncation() {
        let name = "Realtek Gaming 2.5GbE";
        let first = network_title(name, 0);
        let next = network_title(name, 1000);
        assert!(first.contains("x=\"8.0\""));
        assert!(next.contains("x=\"-16.0\""));
        assert_eq!(next.matches(name).count(), 2);
        assert!(next.contains("clip-path"));
        assert_eq!(network_title("Wi-Fi", 0), network_title("Wi-Fi", 1000));
    }
    #[test]
    fn short_names_remain_readable() {
        assert_eq!(short_network_name("Ethernet 2", 14), "Ethernet 2");
        assert_eq!(short_network_name("Wi-Fi", 14), "Wi-Fi");
    }
    #[test]
    fn long_names_are_truncated_on_character_boundaries() {
        assert_eq!(short_network_name("vEthernet (WSL)", 14), "vEthernet (W…");
        assert_eq!(short_network_name("ネットワーク接続", 8), "ネット…");
    }
}

pub fn time_feedback(title: &str, status: &str, mode: &str, time: &str, detail: &str, progress: f32, color: &str) -> (String, serde_json::Value) {
    let title = escape(&short_network_name(title, 26));
    let status = escape(status);
    let mode = escape(mode);
    let time = escape(time);
    let detail = escape(detail);
    let width = 184.0 * progress.clamp(0.0, 1.0);
    let size = if time.len() > 6 { 29 } else { 36 };
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100" viewBox="0 0 200 100">
<rect width="200" height="100" fill="#101215"/>
<text x="8" y="14" font-family="sans-serif" font-size="11" fill="#ffffff">{title}</text>
<text x="192" y="28" text-anchor="end" font-family="sans-serif" font-size="10" fill="{color}">{status}</text>
<text x="8" y="28" font-family="sans-serif" font-size="10" fill="#aab3be">{mode}</text>
<text x="100" y="63" text-anchor="middle" font-family="monospace" font-weight="600" font-size="{size}" fill="{color}">{time}</text>
<rect x="8" y="73" width="184" height="6" rx="2" fill="#30353a"/>
<rect x="8" y="73" width="{width:.2}" height="6" rx="2" fill="{color}"/>
<text x="8" y="94" font-family="sans-serif" font-size="10" fill="#aab3be">{detail}</text>
</svg>"##);
    ("layouts/time-control.json".into(), serde_json::json!({"full-canvas": format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg.as_bytes()))}))
}
