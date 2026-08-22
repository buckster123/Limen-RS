//! Desktop-debug grant. Pure enough to unit-test; the Bevy face just calls it.
//!
//! S2 has no WS. A poke prints `HumanAct::Approve` JSON on stderr. S5 will send
//! that same JSON as a `ClientEvent`.

use limen::HumanAct;

/// Fake `approval_pending` the desktop rig pretends is waiting. Non-zero.
/// Live orbs in S5 come from the daemon; do not reuse this pair on the wire.
pub const FAKE_ACTION: u64 = 1;
pub const FAKE_NONCE: u64 = 2_026_082_202;

#[cfg(test)]
pub const ORB_RADIUS: f32 = 0.055;

/// Grant the fake pending. Always carries `nonce` (gotcha: omit it and agentd
/// ignores the approval).
pub fn grant(action: u64, nonce: u64) -> HumanAct {
    HumanAct::Approve {
        action,
        nonce,
        granted: true,
    }
}

/// Print one `ClientEvent::UserApproval` JSON object on stderr, nothing else
/// on that line so it stays greppable among Bevy logs.
pub fn emit_decision(action: u64, nonce: u64, granted: bool) {
    let act = if granted {
        grant(action, nonce)
    } else {
        HumanAct::Approve {
            action,
            nonce,
            granted: false,
        }
    };
    eprintln!("{}", act.to_json());
}

/// Analytic ray–sphere test. `dir` need not be unit. Hits behind the origin
/// do not count (the sphere is behind the camera). Desktop poke uses mesh
/// picking; this stays as the unit-test stand-in for a later fingertip.
#[cfg(test)]
pub fn ray_hits_sphere(
    origin: bevy::math::Vec3,
    dir: bevy::math::Vec3,
    center: bevy::math::Vec3,
    radius: f32,
) -> bool {
    let Some(dir) = dir.try_normalize() else {
        return false;
    };
    let oc = origin - center;
    let b = oc.dot(dir);
    let c = oc.dot(oc) - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return false;
    }
    let t1 = -b + disc.sqrt();
    t1 >= 0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use apexos_protocol::ClientEvent;
    use bevy::math::Vec3;

    #[test]
    fn deny_json_still_carries_nonce() {
        let j = HumanAct::Approve {
            action: FAKE_ACTION,
            nonce: FAKE_NONCE,
            granted: false,
        }
        .to_json();
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["granted"], false);
        assert_eq!(v["nonce"].as_u64(), Some(FAKE_NONCE));
    }

    #[test]
    fn grant_json_is_user_approval_with_nonce() {
        let j = grant(FAKE_ACTION, FAKE_NONCE).to_json();
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["type"], "user_approval");
        assert_eq!(v["action"], FAKE_ACTION);
        assert_eq!(v["granted"], true);
        assert_eq!(v["nonce"].as_u64(), Some(FAKE_NONCE));
        match serde_json::from_str::<ClientEvent>(&j).unwrap() {
            ClientEvent::UserApproval {
                action,
                nonce,
                granted,
            } => {
                assert_eq!(action.0, FAKE_ACTION);
                assert_eq!(nonce, FAKE_NONCE);
                assert!(granted);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn ray_hits_orb_from_in_front_and_misses_aside() {
        let center = Vec3::new(0.0, 1.22, -0.42);
        let origin = Vec3::new(0.62, 1.48, 0.72);
        let toward = center - origin;
        assert!(ray_hits_sphere(origin, toward, center, ORB_RADIUS));
        assert!(!ray_hits_sphere(
            origin,
            Vec3::new(0.0, 1.0, 0.0),
            center,
            ORB_RADIUS
        ));
        // Behind the camera: sphere along -dir.
        assert!(!ray_hits_sphere(origin, -toward, center, ORB_RADIUS));
    }
}
