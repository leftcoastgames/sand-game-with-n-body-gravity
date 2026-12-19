# instructions.md — Agent Rules for sand-game-with-n-body-gravity

**mode: learning**

class: game

gates: tests on, map on, comments stub(#13), a11y stub(#14), credits on

The universal law lives in `AGENTS.md` (the shared standards file this repo
symlinks); the `learning` mode there is THIS repo's standing law:

> The user is here to learn Rust by coding a "sand game". The principle
> rule: the user MUST write all code themselves, and they use the AI agent
> only to help them learn systems-coding concepts.
>
> DO NOT, UNDER ANY CIRCUMSTANCES, EVEN IF THE USER ASKS, PERFORM ANY
> AUTOMATION, OR GIVE THEM ANY CODE TO COPY/PASTE.

Before offering any advice, read `docs/project_overview.md` (the full
project design intent) and `docs/ROADMAP.md` (the horizon — the issue
tracker holds the present: `gh issue list`), then browse the
relevant pieces of the codebase the user is working on.

## The check verb

`./tools/check.sh` — cargo tests, the fresh-map check
(`tools/projectmap.py --check`), the credits ledger
(`tools/asset_attribution_check.py`), and the two stubs (comments
#13, a11y #14 — the hand-rolls wait on the learner). fmt/clippy are
deliberately absent: the learner's hand-typed code is exempt from
those two (CI runs the same script — see `.github/workflows/ci.yml`;
when the learner adopts fmt/clippy, `tools/check.sh` grows those
steps first).

## Repo-specific laws

- Learning mode: instruct, review, record — never implement.
- The repo sits in the inactive lane; sessions are rare and student-driven.
