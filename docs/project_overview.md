# Project Overview: Sand Game with N-Body Gravity

## Core Concept

A cellular automata simulation where cell rules are defined in the traditional manner (like falling sand games), but with a revolutionary twist: a computed gravity field, solved each frame from the matter distribution, that every atom reads to decide which way "down" falls.

### Traditional Cellular Automata Rules

``` sand
* * *    * * *
* s * -> * _ *
* _ *    * s *
```

Basic sand has this rule, which specifies that the sand should fall down when it detects an empty cell underneath it, and doesn't care what other cells are around it as long as it detects an empty space below.

### The Gravity Field

The gravity field is a scalar potential solved on a quarter-resolution grid from the matter layer's mass density. Every matter cell contributes mass (sand 1.0, water 0.6) to the field cell containing it; the potential relaxes toward the Poisson solution with warm-started red-black Gauss-Seidel sweeps; the cached gradient gives every position a fall vector. Because the equation is linear, multi-pixel gravity superposes exactly — the field is precisely the sum of every source pixel.

**Field Mechanics:**
- **Density**: rebuilt sparsely from `filled_indices` every `FIELD_EVERY` (2) frames
- **Potential**: persistent (warm start), relaxed by `SOLVER_PASSES` (40) Gauss-Seidel sweeps with Dirichlet walls at the play-area edge
- **Fall vector**: the negated potential gradient, in play-cell units, cached per field cell and bilinearly interpolated on sample
- **Range**: the 2D Green's function decays like 1/r, so a planet's pull remains meaningful across the whole grid

The design record — the graviton autopsy, the A–D options pass, the B1 pick, calibration numbers, and known flaws — lives in `docs/gravity-field-options.md`.

### Matter Layer Rule Rotation

The field affects the matter layer by "rotating" each cell's rules to align "down" with the local fall vector. The basic falling rule results in sand falling toward the nearest mass concentration.

**Directional Behavior (by pull magnitude |g|):**
- Weak field (|g| < MAGNITUDE_THRESHOLD): Completely random direction each frame
- Medium field (MAGNITUDE_THRESHOLD ≤ |g| < EVENT_HORIZON): Fall toward the best-fit octant, with octant-boundary fuzziness occasionally rotating the choice ±1
- Strong field (|g| ≥ EVENT_HORIZON): Deterministic movement along the field

All rules (horizontal liquid flow, etc.) are rotated to match the local field, supporting up to eight directions.

## Current Implementation Status

### Completed Features

**Core Architecture:**
- Matter layer with traditional cellular automata rules, plus the computed gravity field (a producer/consumer pair: the field solver produces the fall-vector grid, the CA rules consume it)
- Efficient index tracking with `filled_indices` and `filled_indices_fast` vectors
- Border void cells to prevent out-of-bounds access
    - Border width is configurable via BORDER constant, BORDER constant must remain a higher number than the longest search implemented in the rules to keep rule checking safe
- Rotation system for directional CA rules

**Atom Types (Matter Layer):**
- `Empty`: Vacant cells
- `Sand`: Falls downward, sinks through water, slides diagonally
- `Water`: Falls and spreads horizontally, flows in all directions
- `EastWater` / `WestWater`: Water with directional momentum for faster horizontal flow
- `Void`: Impassable border cells

**Gravity Field:**
- Quarter-resolution grid (188×138): one field cell per 4×4 play cells
- Warm-started Poisson relaxation (red-black Gauss-Seidel, Dirichlet walls)
- Mass density: sand 1.0, water 0.6 per cell
- Refreshed every 2 frames; sampled bilinearly per atom in O(1)

**Rendering:**
- 750×550 pixel simulation window (plus 50px UI border)
- Pixel-based rendering using `pixels` crate
- Debug view (toggle with '0') to visualize the gravity field with color-coded pull directions
- Basic UI with font rendering using `fontdue`
- Simulation view is updated at framerate, but UI is updated "lazily" only when interacted with.

**Interaction:**
- Mouse drawing: Click and drag to place atoms
- Keyboard shortcuts:
  - `1`: Select sand
  - `2`: Select water
  - `0`: Toggle debug view (shows the gravity field)

**Physics:**
- Sand density: Falls through water (25% chance vertical, 33% diagonal)
- Water flow: Falls, spreads horizontally, maintains directional  until stopped
- Gravity: exact superposition of every matter pixel via the linear Poisson field; the pull decays ~1/r from each mass concentration
- Fall direction: the field's best-fit octant, with fuzz-driven rotation in medium-strength fields

**Performance Optimizations:**
- Random sampling from `filled_indices` for rule updates (prevents iteration bias)
- Fast cells get 3 extra passes per frame for rapid movement
- Efficient cell tracking with O(1) add/remove operations

### Technical Stack

**Current Dependencies:**
- `pixels` (0.15): Pixel buffer rendering
- `winit` (0.29): Window creation and event handling
- `fontdue` (0.9): Font rasterization for UI

**Rust Version:** 2024 edition

### Project Structure

```
src/
├── main.rs          # Window setup, event loop, rendering, UI
├── simulation.rs    # Atom types, CA rules, field-driven rotation
├── gravity.rs       # The gravity field: Poisson relaxation, sampling
├── utilities.rs     # Index tracking, helper functions
└── constants.rs     # Simulation dimensions, physics constants
```

### Key Constants

- **Window Size**: 750×550 pixels (+50px UI border)
- **FIELD_SCALE**: 4 (play cells per field cell)
- **FIELD_EVERY**: 2 (frames between field refreshes)
- **SOLVER_PASSES**: 40 (Gauss-Seidel sweeps per refresh)
- **FIELD_COEFF**: 1.0 (density-to-potential coupling)
- **SAND_MASS / WATER_MASS**: 1.0 / 0.6
- **MAGNITUDE_THRESHOLD**: 0.75 (weak pull → random fall)
- **EVENT_HORIZON**: 10.0 (strong pull → deterministic fall)
- **BORDER**: 5 cells (void boundary width)

## Expected Emergent Behavior

This system should produce unique emergent behavior:
- Players can create "planets" of materials that clump together
- Lagrange points form naturally in the valleys between mass concentrations
- Material flows follow curved paths determined by matter distribution
- Dust settles at the field's zero-points between competing wells

## Future Work

**Planned Features:**
- User-defined atom rules via config file (serde_json)
- More GUI controls using egui
- Configurable window/simulation sizes
- Additional atom types (oil, fire, gas, etc.)
- Save/load simulation states
- Performance profiling and optimization

**Technical Improvements:**
- Separate window size from simulation size (scaling/zooming)
- Multi-threading for parallel CA updates
- Better UI layout and controls
- Error handling and logging

**Known Issues:**
- UI text alignment has minor positioning issues
- No proper scaling when window resizes
- Limited atom variety
- No save/load functionality
- Hardcoded rules instead of user-definable
