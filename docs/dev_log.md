# dev_log.md — sand-game-with-n-body-gravity

Append-only. Dated entries: what changed and why — evidence, not law.

## 2026-12-15 — the standards adoption

- Adopted the LCG standards: branch `master` → `main`, `.memory-bank` →
  `docs/`, `AGENTS.md`/`.clinerules` symlinks, CI (learning-mode gate:
  tests only), and the identity sweep.

## 2026-12-23 — the B1 gravity field

- The autopsy of the graviton layer (performance + artifacts) and the
  A–D options pass live in `docs/gravity-field-options.md`; B1 accepted
  by the owner, implemented on `9-the-graviton-vector-directions-rework`
  (local branch, pushed when the work is done).
- `src/gravity.rs`: quarter-resolution warm-started Poisson field
  (red-black Gauss-Seidel, Dirichlet walls), gradient cache, bilinear
  sampling; `match_simulation` now reads the field (octant + fuzz, the
  surviving half of issue #9's plan); the graviton spacetime layer, its
  tracking vectors, the `Graviton` atom, and the `GRAVITON_*` constants
  are deleted; the debug view recolors from the field with the old
  8-color palette.
- The repo's first unit tests (6): radial wells, pull decay, the
  two-clump null point, field decay after mass removal, the octant
  encoding; the ignored `calibration_probe` drove
  `MAGNITUDE_THRESHOLD = 0.75` / `EVENT_HORIZON = 10.0` (provisional).
- Tracker: #11 closed as an exact duplicate of #9; the #9 scope comment
  records the producer/consumer supersession split.
