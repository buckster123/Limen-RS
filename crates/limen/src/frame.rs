//! Inbound WS frames. `session_init` is a gateway greeting, not an `Event`.

use apexos_protocol::Event;
use serde_json::Value;

/// One text frame from the gateway write task.
#[derive(Debug, Clone)]
pub enum InboundFrame {
    /// Server greeting on connect / resume. **Not** in `apexos_protocol::Event`.
    SessionInit {
        session_id: u64,
        history: Vec<Value>,
    },
    Event(Event),
    /// Logged, never fatal. Unknown type tags land here too.
    Undecodable {
        type_tag: String,
        error: String,
    },
}

/// Parse one WS text payload.
///
/// `session_init` (and the Python-agentd compat `hello` that carries `session_id`)
/// is handled as raw JSON. Everything else goes through `Event`.
pub fn parse_frame(raw: &str) -> InboundFrame {
    let v: Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(e) => {
            return InboundFrame::Undecodable {
                type_tag: String::new(),
                error: e.to_string(),
            };
        }
    };
    let type_tag = v
        .get("type")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_owned();

    if type_tag == "session_init" || (type_tag == "hello" && v.get("session_id").is_some()) {
        return InboundFrame::SessionInit {
            session_id: v.get("session_id").and_then(|n| n.as_u64()).unwrap_or(0),
            history: v
                .get("history")
                .and_then(|h| h.as_array())
                .cloned()
                .unwrap_or_default(),
        };
    }

    match serde_json::from_value::<Event>(v) {
        Ok(ev) => InboundFrame::Event(ev),
        Err(e) => InboundFrame::Undecodable {
            type_tag,
            error: e.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_init_is_not_an_event() {
        let raw = r#"{"type":"session_init","session_id":42,"history":[]}"#;
        match parse_frame(raw) {
            InboundFrame::SessionInit {
                session_id,
                history,
            } => {
                assert_eq!(session_id, 42);
                assert!(history.is_empty());
            }
            other => panic!("expected SessionInit, got {other:?}"),
        }
        assert!(
            serde_json::from_str::<Event>(raw).is_err(),
            "session_init must not deserialize as Event — that is the footgun"
        );
    }

    #[test]
    fn session_init_keeps_history() {
        let raw = r#"{"type":"session_init","session_id":7,"history":[
            {"role":"user","content":[{"type":"text","text":"hi"}]}
        ]}"#;
        match parse_frame(raw) {
            InboundFrame::SessionInit { history, .. } => assert_eq!(history.len(), 1),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn agent_text_is_a_typed_event() {
        let raw = r#"{"type":"agent_text","session":42,"delta":"hello"}"#;
        match parse_frame(raw) {
            InboundFrame::Event(Event::AgentText { delta, .. }) => assert_eq!(delta, "hello"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn unknown_type_is_undecodable_not_a_panic() {
        match parse_frame(r#"{"type":"turn_started"}"#) {
            InboundFrame::Undecodable { type_tag, .. } => assert_eq!(type_tag, "turn_started"),
            other => panic!("{other:?}"),
        }
    }
}
