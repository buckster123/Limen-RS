//! Limen-RS core library.
//!
//! All logic lives here; the later `-app` / XR faces are thin over it.
//! See `docs/design.md` for the contract and `docs/CHARTER.md` for the binding decisions.

pub mod act;
pub mod field;
pub mod frame;
pub mod map;
pub mod orb;

pub use act::HumanAct;
pub use field::{Afterimage, Field, Kind, LatchKind, PhenId, Pin, MAX_UNPINNED, MAX_WAKE};
pub use frame::{parse_frame, InboundFrame};
pub use map::{classify_output, BeadKind, PhenomenonIntent, StreamMapper};
pub use orb::{orb_class, OrbClass};
