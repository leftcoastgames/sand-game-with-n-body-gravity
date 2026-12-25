//! Simulation and window dimensions — config via args or a config file is a TODO, so is separating window size from simulation size.
//! Produces: the shared constants (WIDTH, HEIGHT, GRAVITON_MINIMUM, ...) every module reads.
//! Consumes: nothing — the leaf of the crate.

/// Width of the simulation grid and window in pixels
pub const WIDTH: u32 = 750;

/// Height of the simulation grid and window in pixels
pub const HEIGHT: u32 = 550;

/// minimum magnitude value for a graviton to remain alive
pub const GRAVITON_MINIMUM: u8 = 100;

/// falloff for graviton magnitude per cell of distance
pub const GRAVITON_FALLOFF: u8 = 1;

/// "low" magnitude threshold, below this down is random
pub const MAGNITUDE_THRESHOLD: u8 = 150;

/// "high" magnitude threshold, above this down is deterministic
pub const EVENT_HORIZON: u8 = 200;

/// width of void border around edge of simulation
/// must be at least as thick as furthest rule check for safety
pub const BORDER: u32 = 5;