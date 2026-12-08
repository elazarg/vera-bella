//! Real Bellum core: shared records, ports (subsystem interfaces) and the control contract.
//!
//! Design rules (see docs/01-framework.md):
//! - P1 every stored quantity is physical, with a unit in its name or doc comment.
//! - P3 controllers only ever receive an `Observation`, never `&World`.
//! - P8 subsystems are reached through traits in `ports`; any model can be swapped in.
pub mod geom;
pub mod rng;
pub mod terrain;
pub mod wallgrid;
pub mod smokeindex;
pub mod data;
pub mod body;
pub mod person;
pub mod org;
pub mod c2;
pub mod belief;
pub mod control;
pub mod events;
pub mod world;
pub mod ports;

pub use geom::{V2, V3};
pub use rng::Rng;
pub use world::World;

/// Numerical shortcuts that change results only at the rounding level (docs/05-performance.md
/// §4): `V2::len` by `sqrt(x² + y²)` instead of `hypot`, and the voice-reach solver by Newton
/// steps instead of 50 bisections. The `legacy-numerics` feature turns them off and restores the
/// former arithmetic bit for bit.
pub const FAST_NUMERICS: bool = !cfg!(feature = "legacy-numerics");

/// Simulation time in seconds since scenario start.
pub type Time = f64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PersonId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Side(pub u8);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MsgId(pub u64);
