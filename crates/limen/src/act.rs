//! Outbound human acts → the `ClientEvent` JSON the gateway accepts.

/// What the hands / voice / Palm send. Serialized as inbound `ClientEvent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HumanAct {
    HelloNew,
    HelloResume {
        session: u64,
    },
    SetPersona {
        persona: String,
    },
    Prompt {
        text: String,
    },
    Approve {
        action: u64,
        nonce: u64,
        granted: bool,
    },
    Cancel,
}

impl HumanAct {
    /// Wire JSON. `user_approval` always includes `nonce` (zero is a missing
    /// capability and will be rejected server-side — callers must pass the
    /// nonce from the matching `approval_pending`).
    pub fn to_json(&self) -> String {
        match self {
            HumanAct::HelloNew => r#"{"type":"hello","new":true}"#.to_owned(),
            HumanAct::HelloResume { session } => {
                format!(r#"{{"type":"hello","resume_session":{session}}}"#)
            }
            HumanAct::SetPersona { persona } => serde_json::json!({
                "type": "set_persona",
                "persona": persona,
            })
            .to_string(),
            HumanAct::Prompt { text } => serde_json::json!({
                "type": "user_prompt",
                "text": text,
            })
            .to_string(),
            HumanAct::Approve {
                action,
                nonce,
                granted,
            } => serde_json::json!({
                "type": "user_approval",
                "action": action,
                "granted": granted,
                "nonce": nonce,
            })
            .to_string(),
            HumanAct::Cancel => r#"{"type":"user_cancel"}"#.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apexos_protocol::ClientEvent;

    #[test]
    fn approval_always_carries_nonce() {
        let j = HumanAct::Approve {
            action: 5,
            nonce: 881726453012,
            granted: true,
        }
        .to_json();
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["type"], "user_approval");
        assert_eq!(v["action"], 5);
        assert_eq!(v["granted"], true);
        assert_eq!(v["nonce"].as_u64(), Some(881726453012));
        match serde_json::from_str::<ClientEvent>(&j).unwrap() {
            ClientEvent::UserApproval {
                action,
                nonce,
                granted,
            } => {
                assert_eq!(action.0, 5);
                assert_eq!(nonce, 881726453012);
                assert!(granted);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn prompt_and_cancel_round_trip_as_client_events() {
        assert!(matches!(
            serde_json::from_str::<ClientEvent>(&HumanAct::Prompt { text: "hi".into() }.to_json())
                .unwrap(),
            ClientEvent::UserPrompt { text, .. } if text == "hi"
        ));
        assert!(matches!(
            serde_json::from_str::<ClientEvent>(&HumanAct::Cancel.to_json()).unwrap(),
            ClientEvent::UserCancel
        ));
        assert!(matches!(
            serde_json::from_str::<ClientEvent>(&HumanAct::HelloNew.to_json()).unwrap(),
            ClientEvent::Hello { new: true, .. }
        ));
    }
}
