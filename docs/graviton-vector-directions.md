# graviton-vector-directions.md — the direction-vector rework (brainstorm)

Retired verbatim from `docs/current_plan.md` on 2026-12-18 (the
dev-flow wave: brainstorms live as kebab docs; the actionable atom is
issue #9). An AI-summarized design pass the owner kept as the plan of
record; it carries no rulings yet.

## Change 1: How Direction Is Stored

**Currently:** Each graviton stores its direction as one of eight discrete choices (0 through 7), representing the eight compass directions.

**New Approach:** Instead of choosing one of eight directions, each graviton stores a continuous vector with two floating-point components: one representing horizontal force (dx) and one representing vertical force (dy). This allows for any direction at all, not just eight.

**Why:** This naturally handles the geometry problem where diagonal directions should be "stronger" than cardinal ones (since they're mathematically longer). With continuous vectors, diagonals automatically have a length of about 1.414 while cardinals have length 1.0.

## Change 2: Two Constants to Add

You'll need to add two new tuning parameters:

1. **Diffusion Factor:** A number between 0.0 and 1.0 that controls how much each graviton's direction is influenced by averaging with neighbors. Lower means more independent, higher means more "herd behavior."

2. **Gradient Weight:** A multiplier that controls how strongly gravitons point toward mass. Higher makes them more aggressively seek the steepest "uphill" direction.

## Change 3: How Gravitons Update Their Direction

**Current Logic:** Look at neighbors, find the strongest one, set your discrete direction to point at that neighbor.

**New Logic (two-part calculation):**

**Part A - Gradient (Slope Seeking):** For every neighbor that's stronger than you, calculate a vector pointing toward that neighbor. The stronger the neighbor is relative to you, the more weight that vector gets. Sum all these vectors together to get your "gradient" - this represents the gravitational pull toward mass.

**Part B - Diffusion (Social Smoothing):** Average all your neighbors' direction vectors together. This represents peer pressure - gravitons tend to align with the crowd.

**Final Direction:** Blend the gradient and diffusion based on your diffusion factor. If it's 0.25, you use 75% gradient and 25% neighbor average. If there are no neighbors, just use pure gradient.

## Change 4: Default Behavior

You need to implement a default behavior for newly created gravitons: they should start with zero vector (dx = 0, dy = 0), which represents "no direction decided yet."

## Change 5: Reproduction Inheritance

When a graviton reproduces into an empty adjacent cell, the baby graviton should inherit the parent's direction vector rather than being created with no direction.

## Change 6: Converting Back to Discrete for Matter

Your matter atoms still need discrete rotation values (0-7), so you need a conversion function:

**Input:** A continuous direction vector (dx, dy)

**Output:** Two values:
- The best-fit discrete direction (0-7)
- A "fuzziness" value (0.0 to 0.5) representing how close the vector was to that direction

The conversion works by comparing the input vector against the eight possible direction vectors and finding which one aligns most closely (using dot product math). The fuzziness is derived from how good a match it was - perfect alignment = 0.0 fuzziness, halfway between two directions = 0.5 fuzziness.

## Change 7: Probabilistic Rotation

In your matter simulation, when using the direction from a graviton with medium magnitude (not random, not deterministic), you should use that fuzziness value to implement probabilistic rounding:

- If fuzziness is 0, always use the exact discrete direction
- If fuzziness is high, flip a coin to rotate one step clockwise instead
- This creates the "uncertainty" for medium-magnitude gravity fields

## Change 8: Absolute Grid Coordinates

In the graviton direction calculation, use absolute grid coordinates (not rotated coordinates) so your vectors always point to real North/South/East/West on the screen. This makes the math simpler and more intuitive.
