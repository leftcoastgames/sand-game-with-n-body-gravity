# Project Overview: Sand Game with N-Body Gravity

## Core Concept

A cellular automata simulation where cell rules are defined in the traditional manner (like falling sand games), but with a revolutionary twist: a parallel "spacetime layer" that simulates gravity through graviton particles.

### Traditional Cellular Automata Rules

``` sand
* * *    * * *
* s * -> * _ *
* _ *    * s *
```

Basic sand has this rule, which specifies that the sand should fall down when it detects an empty cell underneath it, and doesn't care what other cells are around it as long as it detects an empty space below.

### The Spacetime Layer

The spacetime layer runs in parallel to the matter layer, where "gravitons" reproduce and die, carrying a "magnitude" and "direction" that gets read by the atom sharing its cell when evaluating rules.

**Graviton Mechanics:**
- **Magnitude**: Increased when gravitons clump together (more matter = stronger gravity)
- **Direction**: Points toward the graviton with the highest magnitude
- **Lifecycle**: Strong gravitons reproduce, weak ones die off
- **Best Effort Algorithm**: Gravitons attempt to make themselves correct based on their local universe, resulting in emergent gravity behavior

**Magnitude Calculation:**
- +39 if matter exists in the graviton's own cell
- +27 for each adjacent cell containing matter
- These numbers result in a maximum of 255
- Magnitude is at least as high as the strongest neighbor minus GRAVITON_FALLOFF (1)
    - changing graviton_falloff from 1 has very strange effects on the simulation and can completely break it
- Gravitons die if magnitude falls below GRAVITON_MINIMUM (100)

### Matter Layer Rule Rotation

The spacetime layer affects the matter layer by "rotating" each cell's rules to match the direction of curvature of the graviton sharing its space. The basic falling rule would result in sand falling toward the nearest highest curvature.

**Directional Behavior:**
- **Zero slope (magnitude < MAGNITUDE_THRESHOLD)**: Completely random direction each frame
- **Low slope (GRAVITON_FALLOFF ≤ magnitude < EVENT_HORIZON)**: Biased directional choice toward the slope (50% chance)
- **High slope (magnitude ≥ EVENT_HORIZON)**: 100% deterministic movement toward local maximum curvature

All rules (horizontal liquid flow, etc.) are rotated to match local curvature, supporting up to eight directions.

## Current Implementation Status

### Completed Features

**Core Architecture:**
- Dual-layer simulation (matter layer + spacetime layer)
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

**Spacetime Layer:**
- `Graviton`: Carries magnitude (0-255) and direction (0-7 for 8 directions)
- `Empty`: Vacant spacetime
- `Void`: Border cells (mirrors matter layer)

**Rendering:**
- 750×550 pixel simulation window (plus 50px UI border)
- Pixel-based rendering using `pixels` crate
- Debug view (toggle with '0') to visualize gravitons with color-coded directions
- Basic UI with font rendering using `fontdue`
- Simulation view is updated at framerate, but UI is updated "lazily" only when interacted with.

**Interaction:**
- Mouse drawing: Click and drag to place atoms
- Keyboard shortcuts:
  - `1`: Select sand
  - `2`: Select water
  - `0`: Toggle debug view (shows gravitons)

**Physics:**
- Sand density: Falls through water (25% chance vertical, 33% diagonal)
- Water flow: Falls, spreads horizontally, maintains directional  until stopped
- Graviton reproduction: Spreads to adjacent empty cells when strong enough
- Direction propagation: Strong gravitons propagate direction to directionless neighbors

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
├── simulation.rs    # Atom types, CA rules, spacetime mechanics
├── utilities.rs     # Index tracking, helper functions
└── constants.rs     # Simulation dimensions, physics constants
```

### Key Constants

- **Window Size**: 350×250 pixels (+50px UI border)
- **GRAVITON_MINIMUM**: 100 (minimum magnitude to survive)
- **GRAVITON_FALLOFF**: 1 (magnitude loss per cell distance)
- **MAGNITUDE_THRESHOLD**: 150 (low slope threshold)
- **EVENT_HORIZON**: 200 (high slope threshold)
- **BORDER**: 5 cells (void boundary width)

## Expected Emergent Behavior

This system should produce unique emergent behavior:
- Players can create "planets" of materials that clump together
- Lagrange points form naturally in valleys between graviton clumps
- Material flows follow curved paths determined by matter distribution
- Complex gravitational interactions emerge from simple local rules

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
