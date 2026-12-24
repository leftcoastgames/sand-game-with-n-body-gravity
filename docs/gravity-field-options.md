# gravity-field-options.md — the gravity-field rework (brainstorm)

The options pass for replacing the graviton particle layer, kept as the
design record for issue #9's rework. **B1 was accepted by the owner
2026-12-23** and implemented on the branch
`9-the-graviton-vector-directions-rework`.

It **supersedes the producer half** of `docs/graviton-vector-directions.md`
(Changes 1–5: diffusion blending, gradient weighting, zero-vector
defaults, reproduction inheritance — the graviton bookkeeping). The
**consumer half survives**: Change 6 (continuous vector → best-fit octant
+ fuzziness) and Change 7 (probabilistic rotation for medium fields), now
reading the computed field instead of graviton data. Change 8 (absolute
grid coordinates) is inherent to the field.

## The requirements

1. Every matter pixel is a gravity source.
2. Multi-pixel gravity superposes exactly (the field is the sum of all
   sources — Lagrange points between clumps must appear).
3. Matter falls in the direction its cell's field says, using the
   existing rotation machinery (0–7 octants, 0 = south).
4. Performance: the sim is 750×550; the field must cost a small fraction
   of the frame budget.
5. The field around a clump of matter is circular, centered on its mass —
   no strange artifacts.

## The autopsy — why the graviton layer died

**Performance.** The particle count dwarfed the matter count: one blob's
diffusion halo ran to ~30K gravitons, every one scanned 8 neighbors three
times per frame (steps 2, 3, 6), plus Vec/Option bookkeeping churn per
reproduce/die. The cost scaled with halo area, not mass.

**Artifacts.** Diffusion produced ripple rings; birth/death caused
population oscillation. `vector_to_direction` matched only the 8 exact
unit vectors, so weighted sums like (2, 1) returned `None` and whole
regions fell randomly. `u8.saturating_add` clipped peaks, and
`GRAVITON_MINIMUM = 100` was a hard cliff — a magnitude of 99 behaves
like zero gravity, 100 like strong gravity. The falloff was a linear
cone, not 1/r, so there was no meaningful far field at all.

## The options

| Plan | Superposition | Consumer cost | Producer cost | Artifacts | Notes |
|:---|:---|:---|:---|:---|:---|
| A — clump registry (centroid + mass per blob, direct 1/r sum) | exact per clump, approximate inside clumps | O(#clumps) per atom | O(filled) per frame | coarse single-well per clump | loses intra-clump shape; clump tracking is its own bug farm |
| **B1 — quarter-res Poisson grid, warm-started Gauss–Seidel** | exact by linearity | **O(1)** per atom | ~2M cell updates every 2 frames | minimal (stencil anisotropy) | **chosen** |
| B2 — B1 + multigrid | exact | O(1) | same, but full-depth solves in one pass | minimal | the upgrade: kills cold-start and lag |
| B3 — quadtree-adaptive Poisson | exact | O(1) | less, but complex | refined regions need care | premature now |
| C — Barnes–Hut over cells | near-exact | O(log n) per atom | O(n log n) per frame | low | the real-orbit path: needs velocity consumers |
| D — explicit attractor set | exact for the listed set | O(#attractors) | trivial | clumps aren't point masses | a different game |

**Why B1:** the Poisson equation is linear, so superposition is exact by
construction (requirement 2). The 2D Green's function is log r, so the
pull decays ~1/r — a far field that still matters, which is what makes
Lagrange points appear (requirement 5). The consumer reads a cached
gradient in O(1) — cheaper than the graviton lookup it replaces
(requirement 3, 4). The producer is a fixed budget independent of how
much matter exists. And the producer/consumer split means B2 or C can
replace the solver later without touching a single CA rule.

## The B1 design (as implemented)

- Field grid 188×138 — one field cell per 4×4 play cells
  (`FIELD_SCALE = 4`); atoms quantize movement to 8 directions anyway, so
  quarter resolution is invisible to the consumer.
- Recomputed every 2 frames (`FIELD_EVERY = 2`) — a planet moves ~1 cell
  per frame; the field changes slowly.
- Density ρ rebuilt sparsely from `filled_indices`
  (`SAND_MASS = 1.0`, `WATER_MASS = 0.6`).
- The potential φ is **persistent** (warm start): 40 red-black
  Gauss–Seidel sweeps (`SOLVER_PASSES`) relax
  `φ = avg(4 neighbors) − (FIELD_COEFF/4)·ρ` in place, Dirichlet walls
  (φ = 0) at the grid edge.
- Gradients `gx, gy` (the fall vector, play-cell units) via central
  differences, cached; `sample(x, y)` bilinearly interpolates.
- Consumer bands on the pull magnitude: `< MAGNITUDE_THRESHOLD` random
  fall; `≥ EVENT_HORIZON` deterministic octant; in between, the fuzz
  between octants probabilistically rotates the octant ±1 (issue #9
  Change 7's semantics).
- `vector_to_octant(gx, gy)`: atan2 → nearest 45° step → the repo's
  0–7 code (0 = south), plus fuzz = fractional distance to the octant
  center.
- Debug view: the same 8-color palette, hue by octant, brightness
  `|g|/EVENT_HORIZON` — the field glows out of the dark background.

## Calibration (2026-12-23, 70×70 sand planet)

| probe | cold start | warm (30 updates) |
|:---|:---|:---|
| planet surface | 4.9 | 14.7 |
| 40 cells below the edge | 0.46 | 8.6 |
| 125 below | 0.0007 | 4.1 |
| 225 below | ~0 | 1.1 |

→ `MAGNITUDE_THRESHOLD = 0.75`, `EVENT_HORIZON = 10.0`. Provisional
until played; the probe lives on as the ignored test
`gravity::tests::calibration_probe`.

## Known B1 flaws (the honest list)

- **Cold start.** A freshly drawn planet reaches full well depth only
  after ~a second of refreshes (the warm start accumulates depth).
- **Warm-start lag.** Fast-moving clumps drag a comet tail of residual
  field behind them; deleted mass leaves a ghost halo decaying over
  seconds. Both are B2 multigrid's job to kill.
- **5-point anisotropy.** Diagonal and cardinal directions differ
  slightly in stiffness. If diamond artifacts show up around planets,
  move to a 9-point stencil.
- **No momentum.** Matter rolls along the field gradient, so dust
  settles at field zero-points (this is a feature: matter piles up
  between double wells) but true orbits need a consumer-side velocity
  state — the B2/C era.
- **Dirichlet walls.** Planets hugging the play-area edge have their
  field slightly bent by the boundary.
