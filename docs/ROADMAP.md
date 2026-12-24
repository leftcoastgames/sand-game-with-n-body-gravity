# Roadmap

The dev flow (AGENTS.md §7) is a one-way street: brainstorm docs
(unstandardized, kebab-case, made as needed) → this file (the
standardized map) → feature issues (the atoms) → a feature branch
(`standards/tools/pr.sh start <issue>` names and links it) → PR
(the flow gate) → main.

## Now

- [ ] the graviton vector-directions rework, scoped to B1 (the brainstorm: #9, docs/gravity-field-options.md)

## Next

- [ ] playtest B1's constants (MAGNITUDE_THRESHOLD, EVENT_HORIZON) and tune

## Later

- the B2 multigrid solver (kills the cold-start and warm-start lag flaws)
- the consumer-side velocity state (true orbits)
- the sandbox stays a Rust playground; the learning notes live in the
  dev log, the numbers stay provisional until played
