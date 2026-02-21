// Simulation and window dimensions
// TODO: make this configurable (e.g., via command line args or config file)
// TODO: separate window size from simulation size (for scaling/zooming)

/// Width of the simulation grid and window in pixels
pub const WIDTH: u32 = 750;

/// Height of the simulation grid and window in pixels
pub const HEIGHT: u32 = 550;

/// minimum magnitude value for a graviton to remain alive
pub const GRAVITON_MINIMUM: u8 = 5;

/// falloff for graviton magnitude per cell of distance
pub const GRAVITON_FALLOFF: u8 = 1;