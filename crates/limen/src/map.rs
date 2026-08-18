//! `Event` / gateway greeting → phenomenon intents.

use std::collections::HashMap;

use apexos_protocol::{Event, WorkerState};
use serde_json::Value;

use crate::frame::InboundFrame;
use crate::orb::{orb_class, OrbClass};

/// What a finished filament becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeadKind {
    Image,
    Audio,
    Text,
    Dissolve,
}

/// Scene-facing command. The Bevy/Godot face applies these; it does not parse WS.
#[derive(Debug, Clone, PartialEq)]
pub enum PhenomenonIntent {
    WeatherSettle {
        replay_history: bool,
    },
    WeatherThinking {
        delta: String,
    },
    WeatherError {
        message: String,
    },
    RibbonAppend {
        delta: String,
    },
    RibbonFinish,
    FilamentStart {
        action: u64,
        tool: String,
    },
    FilamentBead {
        action: u64,
        kind: BeadKind,
    },
    FilamentCrack {
        action: u64,
    },
    OrbSpawn {
        action: u64,
        nonce: u64,
        class: OrbClass,
        tool: String,
        args: Value,
    },
    SensorBloom {
        kind: String,
    },
    AttentionBloom,
    WorkerFilament {
        worker: u64,
        state: WorkerState,
    },
}

/// Remembers `ActionId → tool` so `tool_result` (bare id) can be classified.
#[derive(Debug, Default)]
pub struct StreamMapper {
    tools: HashMap<u64, String>,
}

impl StreamMapper {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply_frame(&mut self, frame: &InboundFrame) -> Vec<PhenomenonIntent> {
        match frame {
            InboundFrame::SessionInit { history, .. } => {
                vec![PhenomenonIntent::WeatherSettle {
                    replay_history: !history.is_empty(),
                }]
            }
            InboundFrame::Event(ev) => self.apply_event(ev),
            InboundFrame::Undecodable { .. } => Vec::new(),
        }
    }

    pub fn apply_event(&mut self, ev: &Event) -> Vec<PhenomenonIntent> {
        match ev {
            Event::AgentThinking { delta, .. } => {
                vec![PhenomenonIntent::WeatherThinking {
                    delta: delta.clone(),
                }]
            }
            Event::AgentText { delta, .. } => {
                vec![PhenomenonIntent::RibbonAppend {
                    delta: delta.clone(),
                }]
            }
            Event::TurnComplete { .. } => vec![PhenomenonIntent::RibbonFinish],
            Event::ToolRequested { call, .. } => {
                self.tools.insert(call.id.0, call.tool.clone());
                vec![PhenomenonIntent::FilamentStart {
                    action: call.id.0,
                    tool: call.tool.clone(),
                }]
            }
            Event::ApprovalPending { call, nonce, .. } => {
                self.tools.insert(call.id.0, call.tool.clone());
                vec![PhenomenonIntent::OrbSpawn {
                    action: call.id.0,
                    nonce: *nonce,
                    class: orb_class(&call.tool),
                    tool: call.tool.clone(),
                    args: call.args.clone(),
                }]
            }
            Event::ToolResult { call, output, .. } => {
                let tool = self.tools.remove(&call.0).unwrap_or_default();
                if output.ok {
                    vec![PhenomenonIntent::FilamentBead {
                        action: call.0,
                        kind: classify_output(&tool, &output.content),
                    }]
                } else {
                    vec![PhenomenonIntent::FilamentCrack { action: call.0 }]
                }
            }
            Event::Error { message, .. } => vec![PhenomenonIntent::WeatherError {
                message: message.clone(),
            }],
            Event::SensorAlert { kind, .. } => {
                vec![PhenomenonIntent::SensorBloom { kind: kind.clone() }]
            }
            Event::WakeTriggered => vec![PhenomenonIntent::AttentionBloom],
            Event::WorkerStateChanged { worker, state, .. } => {
                vec![PhenomenonIntent::WorkerFilament {
                    worker: worker.0,
                    state: *state,
                }]
            }
            // Audit / WM / avatar — not a second orb, not a window, not an avatar.
            Event::EvolutionProposed { .. }
            | Event::UserPrompt { .. }
            | Event::UserApproval { .. }
            | Event::UserCancel { .. } => Vec::new(),
            _ => Vec::new(),
        }
    }
}

/// Classify a tool result. `vision.{path,b64}` wins; then known image/audio
/// tools; then path-looking strings in the payload.
pub fn classify_output(tool: &str, content: &Value) -> BeadKind {
    if content.get("vision").is_some() {
        return BeadKind::Image;
    }
    match tool {
        "imaginarium_image_generate"
        | "imaginarium_image_edit"
        | "sketch_snapshot"
        | "screenshot_mirror"
        | "camera_capture" => return BeadKind::Image,
        "download_track" => return BeadKind::Audio,
        t if t.starts_with("audio_") => return BeadKind::Audio,
        _ => {}
    }
    if looks_like(content, &[".png", ".jpg", ".jpeg", ".webp", ".gif"]) {
        return BeadKind::Image;
    }
    if looks_like(content, &[".wav", ".mp3", ".flac", ".ogg", ".m4a"]) {
        return BeadKind::Audio;
    }
    if content.as_str().map(|s| !s.is_empty()).unwrap_or(false) || content.get("text").is_some() {
        BeadKind::Text
    } else {
        BeadKind::Dissolve
    }
}

fn looks_like(content: &Value, suffixes: &[&str]) -> bool {
    fn has_suffix(s: &str, suffixes: &[&str]) -> bool {
        let lower = s.to_ascii_lowercase();
        suffixes.iter().any(|e| lower.ends_with(e))
    }
    match content {
        Value::String(s) => has_suffix(s, suffixes),
        Value::Object(m) => m.values().any(|v| match v {
            Value::String(s) => has_suffix(s, suffixes),
            _ => false,
        }),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::parse_frame;
    use crate::orb::OrbClass;

    fn intents(raw: &str, m: &mut StreamMapper) -> Vec<PhenomenonIntent> {
        m.apply_frame(&parse_frame(raw))
    }

    #[test]
    fn session_init_settles_weather() {
        let mut m = StreamMapper::new();
        assert_eq!(
            intents(
                r#"{"type":"session_init","session_id":1,"history":[]}"#,
                &mut m
            ),
            vec![PhenomenonIntent::WeatherSettle {
                replay_history: false
            }]
        );
    }

    #[test]
    fn agent_text_writes_ribbon_thinking_is_weather() {
        let mut m = StreamMapper::new();
        assert!(matches!(
            intents(
                r#"{"type":"agent_thinking","session":1,"delta":"…"}"#,
                &mut m
            )[0],
            PhenomenonIntent::WeatherThinking { .. }
        ));
        match &intents(r#"{"type":"agent_text","session":1,"delta":"hi"}"#, &mut m)[0] {
            PhenomenonIntent::RibbonAppend { delta } => assert_eq!(delta, "hi"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn approval_pending_spawns_orb_with_nonce_and_class() {
        let mut m = StreamMapper::new();
        let pending = r#"{"type":"approval_pending","session":1,"nonce":99,
            "call":{"id":5,"tool":"run_command","args":{"cmd":"ls"},"needs_approval":false}}"#;
        match &intents(pending, &mut m)[0] {
            PhenomenonIntent::OrbSpawn {
                action,
                nonce,
                class,
                tool,
                ..
            } => {
                assert_eq!(*action, 5);
                assert_eq!(*nonce, 99);
                assert_eq!(*class, OrbClass::Violet);
                assert_eq!(tool, "run_command");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn needs_approval_true_on_tool_requested_does_not_spawn_an_orb() {
        let mut m = StreamMapper::new();
        let req = r#"{"type":"tool_requested","session":1,
            "call":{"id":7,"tool":"run_command","args":{},"needs_approval":true}}"#;
        let out = intents(req, &mut m);
        assert!(matches!(
            out[0],
            PhenomenonIntent::FilamentStart { action: 7, .. }
        ));
        assert!(out
            .iter()
            .all(|i| !matches!(i, PhenomenonIntent::OrbSpawn { .. })));
    }

    #[test]
    fn tool_result_uses_remembered_name_and_bare_id() {
        let mut m = StreamMapper::new();
        intents(
            r#"{"type":"tool_requested","session":1,
            "call":{"id":7,"tool":"sketch_snapshot","args":{},"needs_approval":false}}"#,
            &mut m,
        );
        let result = r#"{"type":"tool_result","session":1,"call":7,
            "output":{"ok":true,"content":{"vision":{"path":"sketches/latest.png"}}}}"#;
        match &intents(result, &mut m)[0] {
            PhenomenonIntent::FilamentBead { action, kind } => {
                assert_eq!(*action, 7);
                assert_eq!(*kind, BeadKind::Image);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn failed_result_cracks() {
        let mut m = StreamMapper::new();
        let raw = r#"{"type":"tool_result","session":1,"call":3,
            "output":{"ok":false,"content":"nope"}}"#;
        assert!(matches!(
            intents(raw, &mut m)[0],
            PhenomenonIntent::FilamentCrack { action: 3 }
        ));
    }

    #[test]
    fn evolution_proposed_is_not_an_orb() {
        let mut m = StreamMapper::new();
        let raw = r#"{"type":"evolution_proposed","id":1,
            "proposal":{"kind":"hot_reload_subsystem","subsystem":"agent"},
            "proposed_by":1}"#;
        assert!(intents(raw, &mut m).is_empty());
    }

    #[test]
    fn classify_vision_and_extensions() {
        let vision = serde_json::json!({"vision":{"path":"x.png"}});
        assert_eq!(classify_output("write_file", &vision), BeadKind::Image);
        assert_eq!(
            classify_output("download_track", &serde_json::json!("ok")),
            BeadKind::Audio
        );
        assert_eq!(
            classify_output("other", &serde_json::json!({"path":"song.wav"})),
            BeadKind::Audio
        );
        assert_eq!(
            classify_output("notify", &serde_json::json!("done")),
            BeadKind::Text
        );
    }
}
