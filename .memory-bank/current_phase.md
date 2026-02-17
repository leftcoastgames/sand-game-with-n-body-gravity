GENERAL IMPLEMENTATION PLAN:

    Phase 1: Hardcoded Sand and Water

    - Just functions, no rule structure
    - Get sand falling working
    - Get water flowing
    
    Between Phases 1 & 2: Baseline CA + Spacetime

    - Complete baseline implementation of CA
        - GUI for showing available atoms
        - input handling for selecting atoms
    - Implement is_liquid (liquids process 
    approx 8x more frequently than solids)
    - Implement Spacetime
        - enum/impl direction
        - struct curvature (magnitude f32, Direction)
        - struct spacetime (vec of curvatures)
        - impl spacetime (update magnitudes, update directions, get direction)
        - fn execute_rule_with_spacetime

    Phase 2: Minimal Rule Structure

    - Define `Rule`, `RuleGrid` (HashMap)
    - Implement `can_apply` and `apply` (struct/impl compiledrule)
    - Create sand rules programmatically (Element struct)
    - Calculate hashmaps at startup (part of compiledrule)
    - Calculate rotated hashmaps (struct rotatedrule)

    Phase 3: Advanced Rules

    - Add `RuleScope` for random selection (struct)
    - Implement `any(x)`, `any(y)` (Rulescope::Modifiers)
    - Handle rule order (implement rulescope to element struct)

    Phase 4: Basic Parser (struct/impl ruleparser, creates a compiledrule based on input file)

    - `element name { }` syntax
    - `given` declarations for element refs
    - Parse `@ => _` style rules
    - Handle whitespace-based layout
    - Parse `=>` separator

    Between phases 4 and 5:

    - add many more atoms with basic rules
    - performance improvements (parallelism?)
    - other things probably

    Phase 5: Full "SpaceTode-R" Language Support

    - All keywords and modifiers
    - Inline Rust for defining custom behavior
    - This phase may take many, many patches to complete,
    since SpaceTode has a lot of features, and is 
    therefore not intended to be done all at once