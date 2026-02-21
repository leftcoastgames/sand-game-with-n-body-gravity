// Simulation and window dimensions
// TODO: make this configurable (e.g., via command line args or config file)
// TODO: separate window size from simulation size (for scaling/zooming)

/// Width of the simulation grid and window in pixels
pub const WIDTH: u32 = 750;

/// Height of the simulation grid and window in pixels
pub const HEIGHT: u32 = 550;

/// minimum magnitude value for a cell to be added to the
/// gravity wells vector
pub const GRAVITY_WELL_MINIMUM: f32 = 0.9;

/// falloff for gravity wells per cell
pub const GRAVITY_FALLOFF: f32 = 0.95;

/// minimum magnitude for a cell to recieve gravity updates
pub const MAGNITUDE_MINIMUM: f32 = 0.1;