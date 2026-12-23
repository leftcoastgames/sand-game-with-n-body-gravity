# decisions.md — sand-game-with-n-body-gravity

Rulings with dates and the why. Append-only; supersessions noted inline.

| Date | Decision | Why |
|:---|:---|:---|
| 2026-12-16 | Adopt the shared LCG standards; the gate stays tests-only while learning | one law across every repo; the learner's hand-typed code is exempt from fmt/clippy/doc discipline |
| 2026-12-23 | Replace the graviton particle layer with a warm-started Poisson relaxation field (plan B1, the brainstorm: docs/gravity-field-options.md) | the particle approach died on performance and artifacts (the autopsy); the field superposes exactly, costs O(1) per atom, and upgrades to B2/Barnes–Hut without touching the CA rules |
| 2026-12-23 | Owner-directed agent implementation for the B1 rework; the learning-mode law otherwise stands | the owner explicitly directed the agent to branch and implement B1 this session; the never-implement rule resumes for the user's own coding |
