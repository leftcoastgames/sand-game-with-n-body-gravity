EVERYTHING HAS CHANGED

GRAVITY WILL BE A SECOND, INVISIBLE CELLULAR AUTOMATA RUNNING IN PARALLEL TO THE FIRST

I will copy the existing, functional and efficient logic from the existing simulation module, and then I'll have two truly parallel layers to the CA - the matter layer (visible atoms) and the spacetime layer (invisible gravitons).  What's more, I can import more of the logic from the Movable Feast Machine here - instead of trying to implement a perfect simulation, I will program "gravitons", which simply give their "best effort" when they get checked.  This is extremely in line with the durable computing concept that the MFM is meant to demonstrate, and highly compatible with cellular automatas.

Instead of calculating curvature direction and magnitude, I will define a new atom, the graviton.  Gravitons carry bits of data - their magnitude and direction - and exist on the spacetime layer, which is the same size as the simulation layer, but only contains gravitons and a void boundary.

When a graviton takes its turn, it first checks for life.  If there is an atom in the same index in the simulation vector, or if it is adjacent to another graviton with a higher magnitude, then it stays alive.  Else, it dies.

If a graviton stays alive, it next checks if it should reproduce.  Gravitons reproduce if they have a magnitude above the gravity well threshold, filling every adjacent and empty cell in the spacetime layer with more gravitons that have an initial magnitude lower than the creating graviton's magnitude, based on the gravity falloff value.

Next, the graviton checks if it should change its magnitude value.  It does this by reading the magnitudes of all of the gravitons in its event window (the 3x3 square around itself), and deciding if it should increase or decrease.  A graviton's magnitude should increase if it is surrounded on most of its sides by stronger gravitons, and decrease if most of its neighbors are weaker.  A graviton that does below the gravity threshold dies.

The final thing a graviton does when it is checked is fix its curvature value to point towards the neighbor with the highest magnitude value.  If the graviton realizes that *it* is the one with the highest magnitude, then it doesn't set a direction (later, when I add atom rule rotations, atoms will evaluate in a totally random direction if no direction is provided, although it will be likely that such an atom is buried on all sides and can't do much).

As a CA is defined by emergent behavior I expect that I haven't thought of everything and it's entirely possible that this won't work at all, but I am 100% commited to this approach now, it sounds so cool.