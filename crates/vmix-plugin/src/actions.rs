use serde_json::Value;
use streamdeck_plugin::{
    streamdeck_action, ActionContext, ActionPayload, DialRotatePayload, EncoderAction,
    KeypadAction, Result, TriggerDescription,
};

use crate::contracts::ActionSettings;
use crate::kind::ActionKind;
use crate::state::AppState;

macro_rules! vmix_key {
    ($name:ident, $uuid:literal, $kind:expr) => {
        #[derive(Default)]
        pub struct $name;

        #[streamdeck_action(uuid = $uuid, settings = ActionSettings, state = AppState)]
        impl KeypadAction for $name {
            async fn on_will_appear(
                &mut self,
                payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                register(ctx, $kind, payload.is_in_multi_action).await;
                Ok(())
            }

            async fn on_will_disappear(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().remove_key(&ctx.identity().context).await;
                Ok(())
            }

            async fn on_did_receive_settings(
                &mut self,
                payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                register(ctx, $kind, payload.is_in_multi_action).await;
                Ok(())
            }

            async fn on_key_down(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().press(&ctx.identity().context);
                Ok(())
            }

            async fn on_key_up(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().release(&ctx.identity().context);
                Ok(())
            }

            async fn on_property_inspector_did_appear(
                &mut self,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().inspector_opened(&ctx.identity().context).await;
                Ok(())
            }

            async fn on_property_inspector_did_disappear(
                &mut self,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().inspector_closed(&ctx.identity().context).await;
                Ok(())
            }

            async fn on_property_inspector_message(
                &mut self,
                payload: &Value,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state()
                    .handle_inspector(&ctx.identity().context, payload.clone());
                Ok(())
            }
        }
    };
}

async fn register(
    ctx: &ActionContext<'_, ActionSettings, AppState>,
    kind: ActionKind,
    multi: bool,
) {
    ctx.state().note_sender(ctx.sender().clone()).await;
    ctx.state()
        .upsert_key(
            &ctx.identity().context,
            kind,
            &ctx.identity().action_id,
            ctx.settings(),
            multi,
        )
        .await;
}

vmix_key!(
    ProgramAction,
    "com.m4rshal.vmix.program",
    ActionKind::Program
);
vmix_key!(
    PreviewAction,
    "com.m4rshal.vmix.preview",
    ActionKind::Preview
);
vmix_key!(
    TallyAction,
    "com.m4rshal.vmix.tally",
    ActionKind::Tally
);
vmix_key!(
    TransitionAction,
    "com.m4rshal.vmix.transition",
    ActionKind::Transition
);
vmix_key!(
    FadeToBlackAction,
    "com.m4rshal.vmix.fadetoblack",
    ActionKind::FadeToBlack
);
vmix_key!(
    OverlayAction,
    "com.m4rshal.vmix.overlay",
    ActionKind::Overlay
);
vmix_key!(
    RecordingAction,
    "com.m4rshal.vmix.recording",
    ActionKind::Recording
);
vmix_key!(
    StreamingAction,
    "com.m4rshal.vmix.streaming",
    ActionKind::Streaming
);
vmix_key!(
    ExternalAction,
    "com.m4rshal.vmix.external",
    ActionKind::External
);
vmix_key!(
    MultiCorderAction,
    "com.m4rshal.vmix.multicorder",
    ActionKind::MultiCorder
);
vmix_key!(
    FullscreenAction,
    "com.m4rshal.vmix.fullscreen",
    ActionKind::Fullscreen
);
vmix_key!(
    ReplayAction,
    "com.m4rshal.vmix.replay",
    ActionKind::Replay
);
vmix_key!(
    MuteAction,
    "com.m4rshal.vmix.mute",
    ActionKind::Mute
);
vmix_key!(
    SoloAction,
    "com.m4rshal.vmix.solo",
    ActionKind::Solo
);
vmix_key!(
    BusSendAction,
    "com.m4rshal.vmix.bussend",
    ActionKind::BusSend
);
vmix_key!(
    PlayAction,
    "com.m4rshal.vmix.play",
    ActionKind::Play
);
vmix_key!(
    ListAction,
    "com.m4rshal.vmix.list",
    ActionKind::List
);
vmix_key!(
    TitleAction,
    "com.m4rshal.vmix.title",
    ActionKind::Title
);
vmix_key!(LoopAction, "com.m4rshal.vmix.loop", ActionKind::Loop);
vmix_key!(
    PlaylistAction,
    "com.m4rshal.vmix.playlist",
    ActionKind::Playlist
);
vmix_key!(
    RestartAction,
    "com.m4rshal.vmix.restart",
    ActionKind::Restart
);
vmix_key!(
    QuickPlayAction,
    "com.m4rshal.vmix.quickplay",
    ActionKind::QuickPlay
);
vmix_key!(
    SnapshotAction,
    "com.m4rshal.vmix.snapshot",
    ActionKind::Snapshot
);
vmix_key!(GoAction, "com.m4rshal.vmix.go", ActionKind::Go);
vmix_key!(
    CountdownAction,
    "com.m4rshal.vmix.countdown",
    ActionKind::Countdown
);
vmix_key!(
    BrowserAction,
    "com.m4rshal.vmix.browser",
    ActionKind::Browser
);
vmix_key!(
    ScriptAction,
    "com.m4rshal.vmix.script",
    ActionKind::Script
);
vmix_key!(
    PresetAction,
    "com.m4rshal.vmix.preset",
    ActionKind::Preset
);
vmix_key!(
    PreviewStepAction,
    "com.m4rshal.vmix.previewstep",
    ActionKind::PreviewStep
);
vmix_key!(PtzAction, "com.m4rshal.vmix.ptz", ActionKind::Ptz);
vmix_key!(
    ReplayCameraAction,
    "com.m4rshal.vmix.replaycamera",
    ActionKind::ReplayCamera
);
vmix_key!(
    AudioAutoAction,
    "com.m4rshal.vmix.audioauto",
    ActionKind::AudioAuto
);
vmix_key!(
    SoloAllOffAction,
    "com.m4rshal.vmix.soloalloff",
    ActionKind::SoloAllOff
);
vmix_key!(
    DataSourceAction,
    "com.m4rshal.vmix.datasource",
    ActionKind::DataSource
);
vmix_key!(
    ShortcutAction,
    "com.m4rshal.vmix.shortcut",
    ActionKind::Shortcut
);
vmix_key!(
    GeneralShortcutAction,
    "com.m4rshal.vmix.shortcut-general",
    ActionKind::Shortcut
);
vmix_key!(
    AudioShortcutAction,
    "com.m4rshal.vmix.shortcut-audio",
    ActionKind::Shortcut
);
vmix_key!(
    TransitionShortcutAction,
    "com.m4rshal.vmix.shortcut-transition",
    ActionKind::Shortcut
);
vmix_key!(
    OutputShortcutAction,
    "com.m4rshal.vmix.shortcut-output",
    ActionKind::Shortcut
);
vmix_key!(
    TitleShortcutAction,
    "com.m4rshal.vmix.shortcut-title",
    ActionKind::Shortcut
);
vmix_key!(
    InputShortcutAction,
    "com.m4rshal.vmix.shortcut-input",
    ActionKind::Shortcut
);
vmix_key!(
    OverlayShortcutAction,
    "com.m4rshal.vmix.shortcut-overlay",
    ActionKind::Shortcut
);
vmix_key!(
    PlaylistShortcutAction,
    "com.m4rshal.vmix.shortcut-playlist",
    ActionKind::Shortcut
);
vmix_key!(
    ScriptingShortcutAction,
    "com.m4rshal.vmix.shortcut-scripting",
    ActionKind::Shortcut
);
vmix_key!(
    ReplayShortcutAction,
    "com.m4rshal.vmix.shortcut-replay",
    ActionKind::Shortcut
);
vmix_key!(
    NdiShortcutAction,
    "com.m4rshal.vmix.shortcut-ndi",
    ActionKind::Shortcut
);
vmix_key!(
    OmtShortcutAction,
    "com.m4rshal.vmix.shortcut-omt",
    ActionKind::Shortcut
);
vmix_key!(
    PtzShortcutAction,
    "com.m4rshal.vmix.shortcut-ptz",
    ActionKind::Shortcut
);
vmix_key!(
    PresetShortcutAction,
    "com.m4rshal.vmix.shortcut-preset",
    ActionKind::Shortcut
);
vmix_key!(
    DataSourcesShortcutAction,
    "com.m4rshal.vmix.shortcut-datasources",
    ActionKind::Shortcut
);
vmix_key!(
    BrowserShortcutAction,
    "com.m4rshal.vmix.shortcut-browser",
    ActionKind::Shortcut
);
vmix_key!(
    RawAction,
    "com.m4rshal.vmix.raw",
    ActionKind::Raw
);
vmix_key!(
    AudioFadeAction,
    "dev.mikanseilaboratory.vmix.audiofade",
    ActionKind::AudioFade
);

macro_rules! vmix_dial {
    ($name:ident, $uuid:literal, $kind:expr) => {
        #[derive(Default)]
        pub struct $name;

        #[streamdeck_action(uuid = $uuid, settings = ActionSettings, state = AppState)]
        impl EncoderAction for $name {
            async fn on_will_appear(
                &mut self,
                payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                register(ctx, $kind, payload.is_in_multi_action).await;
                let _ = ctx.set_trigger_description(trigger_for($kind));
                Ok(())
            }

            async fn on_will_disappear(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().remove_key(&ctx.identity().context).await;
                Ok(())
            }

            async fn on_did_receive_settings(
                &mut self,
                payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                register(ctx, $kind, payload.is_in_multi_action).await;
                let _ = ctx.set_trigger_description(trigger_for($kind));
                Ok(())
            }

            async fn on_dial_rotate(
                &mut self,
                payload: &DialRotatePayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().rotate(&ctx.identity().context, payload.ticks, payload.pressed);
                Ok(())
            }

            async fn on_dial_down(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().dial_down(&ctx.identity().context);
                Ok(())
            }

            async fn on_dial_up(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().dial_up(&ctx.identity().context);
                Ok(())
            }

            async fn on_touch_tap(
                &mut self,
                payload: &streamdeck_plugin::TouchTapPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().touch_tap(&ctx.identity().context, payload.hold);
                Ok(())
            }

            async fn on_property_inspector_did_appear(
                &mut self,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().inspector_opened(&ctx.identity().context).await;
                Ok(())
            }

            async fn on_property_inspector_did_disappear(
                &mut self,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().inspector_closed(&ctx.identity().context).await;
                Ok(())
            }

            async fn on_property_inspector_message(
                &mut self,
                payload: &Value,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state()
                    .handle_inspector(&ctx.identity().context, payload.clone());
                Ok(())
            }
        }
    };
}

fn trigger_for(kind: ActionKind) -> TriggerDescription {
    match kind {
        ActionKind::Volume => TriggerDescription {
            rotate: Some("Volume".into()),
            push: Some("Mute".into()),
            touch: Some("Mute".into()),
            long_touch: None,
        },
        ActionKind::AudioControl => TriggerDescription {
            rotate: Some("Volume ±1.0 dB".into()),
            push: Some("Mute Toggle".into()),
            touch: None,
            long_touch: None,
        },
        ActionKind::ReplayJog => TriggerDescription {
            rotate: Some("Jog frames".into()),
            push: Some("Play / Pause".into()),
            touch: Some("Play / Pause".into()),
            long_touch: None,
        },
        ActionKind::Gain => TriggerDescription {
            rotate: Some("Gain".into()),
            push: Some("Reset 0 dB".into()),
            touch: Some("Reset 0 dB".into()),
            long_touch: None,
        },
        ActionKind::Headphones => TriggerDescription {
            rotate: Some("Headphones".into()),
            push: Some("Full".into()),
            touch: Some("Full".into()),
            long_touch: None,
        },
        ActionKind::Mixer => TriggerDescription {
            rotate: Some("Mixer".into()),
            push: Some("Full".into()),
            touch: Some("Full".into()),
            long_touch: None,
        },
        ActionKind::Rate => TriggerDescription {
            rotate: Some("Rate".into()),
            push: Some("1.00x".into()),
            touch: Some("1.00x".into()),
            long_touch: None,
        },
        ActionKind::ReplaySpeed => TriggerDescription {
            rotate: Some("Replay speed".into()),
            push: Some("Play / Pause".into()),
            touch: Some("Play / Pause".into()),
            long_touch: None,
        },
        ActionKind::Position => TriggerDescription {
            rotate: Some("Position".into()),
            push: Some("Play / Pause".into()),
            touch: Some("Play / Pause".into()),
            long_touch: None,
        },
        ActionKind::CustomCountdown => TriggerDescription { rotate: Some("Adjust time".into()), push: Some("Start / Pause".into()), touch: Some("Reset".into()), long_touch: Some("Default time".into()) },
        ActionKind::MediaControl => TriggerDescription { rotate: Some("Seek".into()), push: Some("Remain / Position".into()), touch: Some("Play / Pause".into()), long_touch: Some("Restart".into()) },
        ActionKind::NetworkMonitor => TriggerDescription { rotate: Some("Select NIC".into()), push: Some("Show NIC".into()), touch: None, long_touch: None },
        ActionKind::RawDial => TriggerDescription {
            rotate: Some("Function".into()),
            push: Some("Function".into()),
            touch: Some("Function".into()),
            long_touch: None,
        },
        _ => TriggerDescription::default(),
    }
}

vmix_dial!(
    VolumeDial,
    "com.m4rshal.vmix.volume",
    ActionKind::Volume
);
vmix_dial!(
    AudioControlDial,
    "com.m4rshal.vmix.audiocontrol",
    ActionKind::AudioControl
);
vmix_dial!(CustomCountdownDial, "com.m4rshal.vmix.customcountdown", ActionKind::CustomCountdown);
vmix_dial!(MediaControlDial, "com.m4rshal.vmix.mediacontrol", ActionKind::MediaControl);
vmix_dial!(
    NetworkMonitorDial,
    "com.m4rshal.vmix.networkmonitor",
    ActionKind::NetworkMonitor
);
vmix_dial!(
    ReplayJogDial,
    "com.m4rshal.vmix.replayjog",
    ActionKind::ReplayJog
);
vmix_dial!(
    GainDial,
    "com.m4rshal.vmix.gain",
    ActionKind::Gain
);
vmix_dial!(
    HeadphonesDial,
    "com.m4rshal.vmix.headphones",
    ActionKind::Headphones
);
vmix_dial!(
    MixerDial,
    "com.m4rshal.vmix.mixer",
    ActionKind::Mixer
);
vmix_dial!(
    RateDial,
    "com.m4rshal.vmix.rate",
    ActionKind::Rate
);
vmix_dial!(
    ReplaySpeedDial,
    "com.m4rshal.vmix.replayspeed",
    ActionKind::ReplaySpeed
);
vmix_dial!(
    PositionDial,
    "com.m4rshal.vmix.position",
    ActionKind::Position
);
vmix_dial!(
    RawDial,
    "com.m4rshal.vmix.rawdial",
    ActionKind::RawDial
);

pub fn force_link() {
    let _ = (
        std::any::TypeId::of::<ProgramAction>(),
        std::any::TypeId::of::<PreviewAction>(),
        std::any::TypeId::of::<TallyAction>(),
        std::any::TypeId::of::<TransitionAction>(),
        std::any::TypeId::of::<FadeToBlackAction>(),
        std::any::TypeId::of::<OverlayAction>(),
        std::any::TypeId::of::<RecordingAction>(),
        std::any::TypeId::of::<StreamingAction>(),
        std::any::TypeId::of::<ExternalAction>(),
        std::any::TypeId::of::<MultiCorderAction>(),
        std::any::TypeId::of::<FullscreenAction>(),
        std::any::TypeId::of::<ReplayAction>(),
        std::any::TypeId::of::<MuteAction>(),
        std::any::TypeId::of::<SoloAction>(),
        std::any::TypeId::of::<BusSendAction>(),
        std::any::TypeId::of::<PlayAction>(),
        std::any::TypeId::of::<ListAction>(),
        std::any::TypeId::of::<TitleAction>(),
        std::any::TypeId::of::<LoopAction>(),
        std::any::TypeId::of::<PlaylistAction>(),
        std::any::TypeId::of::<RestartAction>(),
        std::any::TypeId::of::<QuickPlayAction>(),
        std::any::TypeId::of::<SnapshotAction>(),
        std::any::TypeId::of::<GoAction>(),
        std::any::TypeId::of::<CountdownAction>(),
        std::any::TypeId::of::<BrowserAction>(),
        std::any::TypeId::of::<ScriptAction>(),
        std::any::TypeId::of::<PresetAction>(),
        std::any::TypeId::of::<PreviewStepAction>(),
        std::any::TypeId::of::<PtzAction>(),
        std::any::TypeId::of::<ReplayCameraAction>(),
        std::any::TypeId::of::<AudioAutoAction>(),
        std::any::TypeId::of::<SoloAllOffAction>(),
        std::any::TypeId::of::<DataSourceAction>(),
        std::any::TypeId::of::<ShortcutAction>(),
        std::any::TypeId::of::<GeneralShortcutAction>(),
        std::any::TypeId::of::<AudioShortcutAction>(),
        std::any::TypeId::of::<TransitionShortcutAction>(),
        std::any::TypeId::of::<OutputShortcutAction>(),
        std::any::TypeId::of::<TitleShortcutAction>(),
        std::any::TypeId::of::<InputShortcutAction>(),
        std::any::TypeId::of::<OverlayShortcutAction>(),
        std::any::TypeId::of::<PlaylistShortcutAction>(),
        std::any::TypeId::of::<ScriptingShortcutAction>(),
        std::any::TypeId::of::<ReplayShortcutAction>(),
        std::any::TypeId::of::<NdiShortcutAction>(),
        std::any::TypeId::of::<OmtShortcutAction>(),
        std::any::TypeId::of::<PtzShortcutAction>(),
        std::any::TypeId::of::<PresetShortcutAction>(),
        std::any::TypeId::of::<DataSourcesShortcutAction>(),
        std::any::TypeId::of::<BrowserShortcutAction>(),
        std::any::TypeId::of::<RawAction>(),
        std::any::TypeId::of::<AudioFadeAction>(),
        std::any::TypeId::of::<VolumeDial>(),
        std::any::TypeId::of::<AudioControlDial>(),
        std::any::TypeId::of::<NetworkMonitorDial>(),
        std::any::TypeId::of::<CustomCountdownDial>(),
        std::any::TypeId::of::<MediaControlDial>(),
        std::any::TypeId::of::<ReplayJogDial>(),
        std::any::TypeId::of::<GainDial>(),
        std::any::TypeId::of::<HeadphonesDial>(),
        std::any::TypeId::of::<MixerDial>(),
        std::any::TypeId::of::<RateDial>(),
        std::any::TypeId::of::<ReplaySpeedDial>(),
        std::any::TypeId::of::<PositionDial>(),
        std::any::TypeId::of::<RawDial>(),
    );
}
