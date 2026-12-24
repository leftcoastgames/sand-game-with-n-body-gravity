# Sand Game with N-Body Gravity

A cellular automata simulation where every pixel of matter sources a computed gravity field. Watch materials like sand and water flow toward gravitational wells created by matter clumping together, forming natural "planets" and discovering Lagrange points in the curvature.

## Features

- **Computed gravity field**: A warm-started Poisson relaxation solved from the matter distribution — exact multi-pixel superposition, ~1/r falloff
- **Dynamic gravity**: Draw a planet, and its well deepens and reshapes the whole grid's fall directions
- **Rule rotation**: Cell rules rotate to follow the local field direction (up to 8 directions)
- **Interactive sandbox**: Draw materials with your mouse and watch them interact
- **Debug visualization**: Toggle a special view to see the gravity field, color-coded by pull direction and strength
- **Multiple material types**: Sand (falls, sinks through water) and Water (flows, spreads)

## Installation

### Prerequisites

- **Rust**: Install Rust using [rustup](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

### Building from Source

1. Clone the repository:
   ```bash
   git clone https://github.com/leftcoastgames/sand-game-with-n-body-gravity.git
   cd sand-game-with-n-body-gravity
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

3. Run the simulation:
   ```bash
   cargo run --release
   ```

Or simply run directly (easier but worse performance):
```bash
cargo run
```

## Usage

### Controls

**Mouse:**
- **Left Click + Drag**: Draw selected material
- **Click on UI area**: Interact with UI elements (future feature)

**Keyboard:**
- `1`: Select **Sand** material
- `2`: Select **Water** material
- `0`: Toggle **Debug View** (visualizes the gravity field with color-coded pull directions)

**Window:**
- Close the window to exit the application

## Technical Details

### How It Works

The simulation pairs traditional falling-sand rules with a computed gravity field:

1. **Matter Layer**: Traditional falling sand-style rules for atoms
2. **Gravity Field**: A quarter-resolution potential solved from the matter distribution each frame

**Field Mechanics:**
- Every matter pixel contributes mass to the field (sand 1.0, water 0.6)
- The potential relaxes toward the Poisson solution with warm-started Gauss-Seidel sweeps
- Because the equation is linear, gravity superposes exactly — the field is the sum of every source pixel
- The 2D potential decays ~1/r, so a planet's pull reaches across the whole grid

**Rule Rotation:**
- Cells sample the field's fall vector at their position
- Rules rotate to align "down" with the local field
- Weak pull: random direction
- Medium pull: best-fit direction with fuzz-driven rotation
- Strong pull: always moves along the field

### Performance

- **Grid size**: 750×550 pixels (487,500 cells)
- **Optimized updates**: Random sampling prevents iteration bias
- **Fast cells**: Moving liquids get 3 extra passes per frame for rapid flow
- **Efficient tracking**: O(1) cell addition/removal from update lists

### Project Structure

```
sand-game-with-n-body-gravity/
├── src/
│   ├── main.rs          # Window setup, event loop, rendering
│   ├── simulation.rs    # Atom types, CA rules, field-driven rotation
│   ├── gravity.rs       # The gravity field: Poisson relaxation, sampling
│   ├── utilities.rs     # Index tracking, helper functions
│   └── constants.rs     # Simulation dimensions, physics constants
├── docs/                # Development documentation
├── Cargo.toml           # Rust project configuration
└── README.md            # This file
```

### Key Constants

You can modify these constants in `src/constants.rs`:

- `WIDTH`: Simulation width (default: 750)
- `HEIGHT`: Simulation height (default: 550)
- `FIELD_SCALE`: Play cells per gravity field cell (default: 4)
- `FIELD_EVERY`: Frames between field refreshes (default: 2)
- `SOLVER_PASSES`: Gauss-Seidel sweeps per refresh (default: 40)
- `FIELD_COEFF`: Density-to-potential coupling (default: 1.0)
- `SAND_MASS` / `WATER_MASS`: Per-atom mass weights (default: 1.0 / 0.6)
- `MAGNITUDE_THRESHOLD`: Weak pull threshold (default: 0.75)
- `EVENT_HORIZON`: Strong pull threshold (default: 10.0)
- `BORDER`: Void boundary width (default: 5)

### Adding New Atom Types

To add a new atom type:

1. Add the variant to the `Atom` enum in `src/simulation.rs`
2. Implement rules in `match_simulation()` in `src/simulation.rs`
3. Add rendering code in `update_pixels()` in `src/main.rs`
4. (Optional) Add a keyboard shortcut in `main.rs`

## Future Plans

- [ ] User-defined atom rules via config file
- [ ] GUI controls using egui
- [ ] Configurable window/simulation sizes
- [ ] Additional atom types (oil, fire, gas, stone, etc.)
- [ ] Save/load simulation states
- [ ] Performance profiling and optimization
- [ ] Multi-threading for parallel updates
- [ ] Better UI with mouse-based material selection

## Known Issues

- UI text has minor alignment issues
- Window resizing doesn't properly scale the simulation
- Limited variety of materials
- No save/load functionality
- Hardcoded rules instead of user-definable

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

Areas where help would be appreciated:
- Additional atom types and rules
- UI improvements
- Performance optimizations
- Documentation improvements
- Bug fixes

## Credits

The sand game is built by Corey Dunaway (corey@dunaway.io) as a
learning project, on the shoulders of winit, fontdue, and the Rust
ecosystem. The fleet conventions live in the
[standards repo](https://github.com/leftcoastgames/standards).

## License

This project is licensed under the **GNU General Public License v3.0 (GPL 3.0)**.

This is a copyleft license that:
- Allows you to freely use, modify, and distribute the software
- Requires that derivative works also be licensed under GPL 3.0
- Requires that source code be made available when distributing the software
- Allows commercial use
- Includes patent protections
- Prevents Tivoization (hardware that prevents modification)

See the [LICENSE](LICENSE) file for the full legal text or visit [https://www.gnu.org/licenses/gpl-3.0.html](https://www.gnu.org/licenses/gpl-3.0.html) for more information.

## Acknowledgments

Built with:
- [Rust](https://www.rust-lang.org/) - Systems programming language
- [pixels](https://github.com/parasyte/pixels) - Tiny pixel rendering library
- [winit](https://github.com/rust-windowing/winit) - Window creation library
- [fontdue](https://github.com/mooman219/fontdue) - Font rasterization library

## Contact

For questions or feedback, please open an issue on GitHub or contact the maintainer.
