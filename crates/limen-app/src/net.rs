//! WS ingest + a thin outbound for desktop-debug prompts.
//!
//! Bevy owns main; this module runs a tokio runtime on a side thread.
//! S3: login + `session_init` + weather. S4: `user_prompt` out so the ribbon
//! can write from a live turn. Poke still stays on stderr until S5.
//! Never `#[tokio::main]`.

use std::sync::{mpsc, Mutex};
use std::thread;
use std::time::Duration;

use bevy::prelude::Resource;
use futures_util::{SinkExt, StreamExt};
use limen::{parse_frame, HumanAct, InboundFrame, StreamMapper};
use serde_json::Value;
use tokio::sync::mpsc as tokio_mpsc;
use tokio_tungstenite::tungstenite::Message;

const BACKOFF_MIN: u64 = 2;
const BACKOFF_MAX: u64 = 30;

/// Frames the Bevy face applies. The net thread never touches ECS.
#[derive(Debug, Clone)]
pub enum NetEvent {
    Gone { reason: String },
    SessionInit { session_id: u64, history_len: usize },
    Intent(limen::PhenomenonIntent),
    Undecodable { type_tag: String, error: String },
}

#[derive(Resource)]
pub struct NetInbox {
    rx: Mutex<mpsc::Receiver<NetEvent>>,
}

/// Bevy → net thread. JSON is a `ClientEvent`; S4 only sends `user_prompt`.
#[derive(Resource, Clone)]
pub struct NetOutbox {
    tx: tokio_mpsc::UnboundedSender<String>,
}

impl NetOutbox {
    pub fn send_act(&self, act: &HumanAct) -> Result<(), &'static str> {
        self.tx.send(act.to_json()).map_err(|_| "net thread gone")
    }
}

impl NetInbox {
    pub fn drain(&self, max: usize) -> Vec<NetEvent> {
        let mut out = Vec::new();
        let Ok(rx) = self.rx.lock() else {
            return out;
        };
        while out.len() < max {
            match rx.try_recv() {
                Ok(ev) => out.push(ev),
                Err(_) => break,
            }
        }
        out
    }
}

/// Spawn the net thread. Safe to call before `App::run`.
pub fn boot() -> (NetInbox, NetOutbox) {
    let (tx, rx) = mpsc::channel();
    let (out_tx, out_rx) = tokio_mpsc::unbounded_channel();
    thread::Builder::new()
        .name("limen-net".into())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("tokio runtime");
            rt.block_on(connect_loop(tx, out_rx));
        })
        .expect("limen-net thread");
    (NetInbox { rx: Mutex::new(rx) }, NetOutbox { tx: out_tx })
}

#[derive(Debug, Clone)]
struct NetCfg {
    http_base: Option<String>,
    ws_override: Option<String>,
    token: Option<String>,
    user: Option<String>,
    pin: Option<String>,
}

impl NetCfg {
    fn from_env() -> Self {
        fn nonempty(key: &str) -> Option<String> {
            std::env::var(key).ok().filter(|s| !s.is_empty())
        }
        Self {
            http_base: nonempty("LIMEN_AGENTD"),
            ws_override: nonempty("LIMEN_WS"),
            token: nonempty("LIMEN_TOKEN"),
            user: nonempty("LIMEN_USER"),
            pin: nonempty("LIMEN_PIN"),
        }
    }
}

pub fn derive_ws(http_base: &str) -> String {
    let t = http_base.trim_end_matches('/');
    if let Some(rest) = t.strip_prefix("https://") {
        format!("wss://{rest}/ws")
    } else if let Some(rest) = t.strip_prefix("http://") {
        format!("ws://{rest}/ws")
    } else {
        format!("{t}/ws")
    }
}

pub fn with_token(ws: &str, token: Option<&str>) -> String {
    match token {
        Some(t) if !t.is_empty() => {
            let sep = if ws.contains('?') { '&' } else { '?' };
            format!("{ws}{sep}token={t}")
        }
        _ => ws.to_owned(),
    }
}

pub fn redact_ws(url: &str) -> String {
    if let Some(i) = url.find("token=") {
        let head = &url[..i + 6];
        let rest = &url[i + 6..];
        let after = rest.find('&').map(|j| &rest[j..]).unwrap_or("");
        format!("{head}***{after}")
    } else {
        url.to_owned()
    }
}

async fn connect_loop(
    tx: mpsc::Sender<NetEvent>,
    mut out_rx: tokio_mpsc::UnboundedReceiver<String>,
) {
    let cfg = NetCfg::from_env();
    if cfg.http_base.is_none() && cfg.ws_override.is_none() {
        let _ = tx.send(NetEvent::Gone {
            reason: "LIMEN_AGENTD unset — no node".into(),
        });
        std::future::pending::<()>().await;
        return;
    }

    let mut backoff = BACKOFF_MIN;
    let mut last_session: Option<u64> = None;
    loop {
        match one_session(&cfg, last_session, &tx, &mut out_rx).await {
            Ok(session_id) => {
                last_session = Some(session_id);
                backoff = BACKOFF_MIN;
                let _ = tx.send(NetEvent::Gone {
                    reason: "ws disconnected".into(),
                });
                tokio::time::sleep(Duration::from_secs(backoff)).await;
            }
            Err(reason) => {
                let _ = tx.send(NetEvent::Gone {
                    reason: reason.clone(),
                });
                eprintln!("limen-net: {reason} — retry in {backoff}s");
                tokio::time::sleep(Duration::from_secs(backoff)).await;
                backoff = (backoff * 2).min(BACKOFF_MAX);
            }
        }
    }
}

async fn one_session(
    cfg: &NetCfg,
    last_session: Option<u64>,
    tx: &mpsc::Sender<NetEvent>,
    out_rx: &mut tokio_mpsc::UnboundedReceiver<String>,
) -> Result<u64, String> {
    let token = resolve_token(cfg)?;
    let ws = cfg
        .ws_override
        .clone()
        .unwrap_or_else(|| derive_ws(cfg.http_base.as_deref().unwrap_or("http://127.0.0.1:8787")));
    let url = with_token(&ws, token.as_deref());
    eprintln!("limen-net: connecting {}", redact_ws(&url));

    let (ws_stream, _) = tokio_tungstenite::connect_async(&url)
        .await
        .map_err(|e| format!("ws connect failed: {e}"))?;
    let (mut write, mut read) = ws_stream.split();

    // Server speaks first. Resume is optional: hello{resume_session} on a
    // live socket after we already had an id.
    if let Some(id) = last_session {
        let hello = HumanAct::HelloResume { session: id }.to_json();
        eprintln!("limen-net: hello resume_session={id}");
        write.send(Message::Text(hello.into())).await.ok();
    }

    let mut mapper = StreamMapper::new();
    let mut session_id = 0_u64;
    let mut pending: Vec<String> = Vec::new();

    loop {
        tokio::select! {
            biased;
            msg = read.next() => {
                let Some(msg) = msg else {
                    break;
                };
                let msg = msg.map_err(|e| format!("ws read: {e}"))?;
                let text = match msg {
                    Message::Text(t) => t.to_string(),
                    Message::Close(_) => {
                        return Err("ws closed".into());
                    }
                    _ => continue,
                };
                match parse_frame(&text) {
                    InboundFrame::SessionInit {
                        session_id: id,
                        history,
                    } => {
                        session_id = id;
                        eprintln!(
                            "limen-net: session_init session_id={id} history={}",
                            history.len()
                        );
                        let _ = tx.send(NetEvent::SessionInit {
                            session_id: id,
                            history_len: history.len(),
                        });
                        for intent in mapper.apply_frame(&InboundFrame::SessionInit {
                            session_id: id,
                            history,
                        }) {
                            let _ = tx.send(NetEvent::Intent(intent));
                        }
                        for json in pending.drain(..) {
                            write.send(Message::Text(json.into())).await.ok();
                        }
                    }
                    frame @ InboundFrame::Event(_) => {
                        for intent in mapper.apply_frame(&frame) {
                            let _ = tx.send(NetEvent::Intent(intent));
                        }
                    }
                    InboundFrame::Undecodable { type_tag, error } => {
                        eprintln!("limen-net: undecodable type={type_tag} err={error}");
                        let _ = tx.send(NetEvent::Undecodable { type_tag, error });
                    }
                }
            }
            out = out_rx.recv() => {
                let Some(json) = out else {
                    return Err("outbox closed".into());
                };
                let n = json.len();
                eprintln!("limen-net: outbound {n} bytes");
                if session_id == 0 {
                    pending.push(json);
                } else {
                    write.send(Message::Text(json.into())).await.ok();
                }
            }
        }
    }
    if session_id == 0 {
        Err("ws ended before session_init".into())
    } else {
        Ok(session_id)
    }
}

fn resolve_token(cfg: &NetCfg) -> Result<Option<String>, String> {
    if let Some(t) = &cfg.token {
        return Ok(Some(t.clone()));
    }
    let Some(base) = cfg.http_base.as_deref() else {
        return Ok(None);
    };
    let Some(pin) = cfg.pin.as_deref() else {
        // Loopback agentd may accept an untokened WS (dev). Try anyway.
        return Ok(None);
    };
    let user = cfg
        .user
        .clone()
        .or_else(|| default_user(base))
        .unwrap_or_else(|| "owner".into());
    login(base, &user, pin).map(Some)
}

fn default_user(base: &str) -> Option<String> {
    let url = format!("{}/api/auth/profiles", base.trim_end_matches('/'));
    let v: Value = ureq::get(&url).call().ok()?.into_json().ok()?;
    v.get("default_user")
        .and_then(|d| d.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_owned())
        .or_else(|| {
            v.get("users")
                .and_then(|u| u.as_array())
                .and_then(|a| a.first())
                .and_then(|u| u.get("id"))
                .and_then(|id| id.as_str())
                .map(|s| s.to_owned())
        })
}

fn login(base: &str, user: &str, pin: &str) -> Result<String, String> {
    let url = format!("{}/api/auth/login", base.trim_end_matches('/'));
    let resp = ureq::post(&url)
        .send_json(ureq::json!({ "user_id": user, "pin": pin }))
        .map_err(|e| format!("login HTTP: {e}"))?;
    let v: Value = resp.into_json().map_err(|e| format!("login JSON: {e}"))?;
    if v.get("ok").and_then(|ok| ok.as_bool()) != Some(true) {
        return Err("login refused (check LIMEN_USER / LIMEN_PIN)".into());
    }
    v.get("token")
        .and_then(|t| t.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_owned())
        .ok_or_else(|| "login ok but token missing".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_ws_http_and_https() {
        assert_eq!(
            derive_ws("http://127.0.0.1:18787"),
            "ws://127.0.0.1:18787/ws"
        );
        assert_eq!(
            derive_ws("https://apex.local:8787/"),
            "wss://apex.local:8787/ws"
        );
    }

    #[test]
    fn token_is_redacted() {
        let u = with_token("ws://h/ws", Some("sekrit"));
        assert!(u.contains("token=sekrit"));
        let r = redact_ws(&u);
        assert!(!r.contains("sekrit"));
        assert!(r.contains("token=***"));
    }

    #[test]
    fn session_init_is_not_event() {
        match parse_frame(r#"{"type":"session_init","session_id":7,"history":[]}"#) {
            InboundFrame::SessionInit { session_id, .. } => assert_eq!(session_id, 7),
            other => panic!("{other:?}"),
        }
    }
}
