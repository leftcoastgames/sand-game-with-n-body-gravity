My core idea is this: cell rules are defined in the same way it is in other cellular automata, for example: 

``` sand
* * *    * * *
* s * -> * _ *
* _ *    * s *
```

Basic sand has this rule, which specifies that the sand should fall down when it detects an empty cell underneath it, and doesn't care what other cells are around it as long as it detects an empty space below. 

The core difference, however, is what I call the "spacetime layer".  The spacetime layer is a cellular automata that runs in parallel to the matter layer, in which "gravitons" reproduce and die, and carry with them a "magnitude" and a "direction", which gets read by the atom that shares its cell with the graviton when it evaluates its own rule.

Magnitude is increased when gravitons clump together.  Direction points towards the graviton with the highest magnitude.  This will be achieved via a "best effort" style algorithm - when a graviton is evaluated it will have a logic chain that attempts to make itself correct based on what it can see of the universe around it, and the implications of that chain will be that clumps of gravitons achieve higher magnitudes, higher magnitudes cause more gravitons to be created, a loss of matter causes gravitons to die off, and the direction of each graviton is frequently updated to point towards the local area of highest gravity.

This effects the "matter layer" by "rotating" each cell's rules to match the direction of curvature of the graviton that the atom shares a space with.  The basic falling rule above would result in the sand falling towards the nearest highest curvature, and all other rules, such as horizontal movement of liquids or the floating movement of oil on water, would also be rotated to match the local curvature, up to eight directions. 

At zero slope the behavior of cells should have a totally random direction each frame, while at low slopes it should have a biased directional choice towards the slope, and at high slopes (above a configurable "event horizon") the movement becomes 100% deterministic towards the local maximum curvature.

This should give unique emergent behavior to any other CA.  The player should be able to create "planets" of materials which clump together, and then naturally find "lagrange points" in the valleys between them that form in the curvature.

The project will be coded purely in rust, and will draw the cells to the screen using the pixels crate, will read user-defined atom rules with serde_json, will create a game window with winit, and will create a simple gui with egui.