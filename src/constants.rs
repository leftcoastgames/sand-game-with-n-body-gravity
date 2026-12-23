// Simulation and window dimensions
// TODO: make this configurable (e.g., via command line args or config file)
// TODO: separate window size from simulation size (for scaling/zooming)

/// Width of the simulation grid and window in pixels
pub const WIDTH: u32 = 750;

/// Height of the simulation grid and window in pixels
pub const HEIGHT: u32 = 550;

/// sim cells per gravity field cell (the field runs at 1/FIELD_SCALE resolution)
pub const FIELD_SCALE: u32 = 4;

/// frames between gravity field recomputes (the field changes slowly, planets drift ~1 cell/frame)
pub const FIELD_EVERY: u32 = 2;

/// red-black Gauss-Seidel relaxation sweeps per field update
pub const SOLVER_PASSES: u32 = 40;

/// coupling between mass density and potential depth (the field's 4*pi*G)
pub const FIELD_COEFF: f32 = 1.0;

/// mass a single sand atom contributes to the field density
pub const SAND_MASS: f32 = 1.0;

/// mass a single water atom contributes to the field density
pub const WATER_MASS: f32 = 0.6;

/// "low" pull threshold, below this down is random (provisional until played)
pub const MAGNITUDE_THRESHOLD: f32 = 0.75;

/// "high" pull threshold, above this down is deterministic (provisional until played)
pub const EVENT_HORIZON: f32 = 10.0;

/// width of void border around edge of simulation
/// must be at least as thick as furthest rule check for safety
pub const BORDER: u32 = 5;
