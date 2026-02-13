My core idea is this: cell rules are defined in the same way it is in other cellular automata, for example: 

``` sand
* * *    * * *
* s * -> * _ *
* _ *    * s *
```

Basic sand has this rule, which specifies that the sand should fall down when it detects an empty cell underneath it, and doesn't care what other cells are around it as long as it detects an empty space below. 

The core difference, however, is what I call the "spacetime layer".  Each cell in the simulation, in addition to the "matter layer" which contains its current cell type (empty, sand, water, etc) also has a corresponding spacetime cell, which tracks "curvature".  Curvature has two components, magnitude and direction. 

Magnitude increases when a cell is "filled" on the matter layer, and each cell with positive magnitude increases the magnitude of cells around it.  The effect should be that larger groups of "filled" cells generate higher peak magnitudes, and that the peak magnitude ends up at the "center of mass" for the group of cells. 

Direction is calculated more simply.  It points in the direction of increasing magnitude.

This effects the cellular automata by "rotating" each cell's rules to match the direction of curvature for its current spacetime.  The basic falling rule above would result in the sand falling towards the nearest highest curvature, and all other rules, such as horizontal movement of liquids or the floating movement of oil on water, would also be rotated to match the local curvature, up to eight directions. 

At zero slope the behavior of cells should have a totally random direction each frame, while at low slopes it should have a biased directional choice towards the slope, and at high slopes (above a configurable "event horizon") the movement becomes 100% deterministic towards the local maximum curvature.

This should give unique emergent behavior to any other CA.  The player should be able to create "planets" of materials which clump together, and then naturally find "lagrange points" in the valleys between them that form in the curvature.

The project will be coded purely in rust, and will draw the cells to the screen using the pixels crate, will read user-defined atom rules with serde_json, will create a game window with winit, and will create a simple gui with egui.