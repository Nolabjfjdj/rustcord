//! Native port of Vencord FakeDeafen.
//!
//! The plugin changes only the mute/deafen flags sent to Discord. RustCord's
//! local audio engine continues to use the user's real mute/deafen settings.

use crate::{Category, Cx, Plugin, PluginMeta, SettingDef};

pub const ID: &str = "FakeDeafen";

pub struct FakeDeafen;

impl Plugin for FakeDeafen {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "FakeDeafen",
            description: "Send muted/deafened voice status to Discord without muting your local microphone or speakers.",
            authors: &["LaBanane415"],
            vencord_equivalent: Some("FakeDeafen"),
            default_enabled: false,
            category: Category::VoiceAndVideo,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("fakeMute", "Fake Mute", "Tell Discord that your microphone is muted.", true),
            SettingDef::bool("fakeDeafen", "Fake Deafen", "Tell Discord that you are deafened.", true),
        ]
    }

    fn voice_state(&mut self, cx: &Cx, mute: &mut bool, deaf: &mut bool) {
        let fake_mute = cx.settings.bool("fakeMute");
        let fake_deafen = cx.settings.bool("fakeDeafen");
        if fake_mute || fake_deafen {
            *mute = true;
        }
        if fake_deafen {
            *deaf = true;
        }
    }
}
