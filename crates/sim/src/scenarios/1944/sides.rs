//! The sides of the 1944 pack's scenarios (data/eras/1944/pack.toml `sides = ["us", "german"]`):
//! side 0 fields the US army, side 1 the German. Era-specific names for the neutral side indices;
//! the scenario API (`ScenarioConfig`, `Scenario`) uses only `Side(i)`.
use rb_core::Side;

pub const US: Side = Side(0);
pub const GER: Side = Side(1);
