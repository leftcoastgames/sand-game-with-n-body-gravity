use winit::dpi::PhysicalPosition;

use crate::constants::{BORDER,MAGNITUDE_THRESHOLD,EVENT_HORIZON,HEIGHT,WIDTH};

use crate::gravity::{GravityField,vector_to_octant};

use crate::utilities::{is_filled,move_fast_cell,move_filled_cell,mark_fast_cell,remove_fast_cell,get_sim_index,mark_filled_cell,fast_random_range,sim_index_to_xy};

/// Atom types that can exist in the simulation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Atom {
    Empty,
    Sand,
    Water,
    EastWater,
    WestWater,
    Void,
}

// directional offsets for rotation logic   
pub const DIRECTION_OFFSETS: [(i16, i16); 8] = [
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
];

// precomputed rotation offsets for each direction
struct RotationData {
    rotation: u8, 
    rotated_offsets: [(i16, i16); 8]
}

impl RotationData {
    fn new(rotation: u8) -> Self {
        let mut rotated_offsets = [(0i16, 0i16); 8];
        for (i, &offset) in DIRECTION_OFFSETS.iter().enumerate() {
            let rotated_dir = (i as u8 + rotation) % 8;
            rotated_offsets[i] = DIRECTION_OFFSETS[rotated_dir as usize];
        }
        RotationData { rotation, rotated_offsets }
    }
    
    fn rotated_index(&self, index: usize, direction: u8) -> usize {
    let (dx, dy) = self.rotated_offsets[direction as usize];
    (index as i64 + dx as i64 + dy as i64 * (WIDTH + BORDER * 2) as i64) as usize
    }
}

/// Draws the selected atom at the mouse position if the cell is empty
pub fn draw_selected_atom(position: &PhysicalPosition<f64>, simulation: &mut Vec<Atom>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices: &mut Vec<usize>, selected_atom: &Atom) {    
    // get mouse position (rounded to nearest integer for grid coordinates)
    let x = position.x.round();
    let y = position.y.round();

    // check bounds and verify cell is empty before placing
    if x >= 0.0 && y >= 0.0 && x < WIDTH as f64 && y < HEIGHT as f64 {
        let sim_index = get_sim_index(x as u32, y as u32);
        if !is_filled(sim_index, cell_to_vec_index) {

            // create selected atom at this position
            simulation[sim_index] = *selected_atom;
            mark_filled_cell(sim_index, filled_indices, cell_to_vec_index);
        }
    }
}

/// Processes all cellular automata rules for the atom at the given index
/// This is the core simulation update function that applies movement rules
/// based on the atom type and neighboring cells
pub fn match_simulation(index: usize, simulation: &mut Vec<Atom>, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>, field: &GravityField) {
    // the gravity field decides which way "down" is for this atom
    let (x, y) = sim_index_to_xy(index);
    let (gx, gy) = field.sample(x, y);
    let magnitude = (gx * gx + gy * gy).sqrt();

    let rotation = if magnitude < MAGNITUDE_THRESHOLD {
        // weak pull: no direction decided, fall randomly
        fast_random_range(8) as u8

    } else {
        let (octant, fuzz) = vector_to_octant(gx, gy);

        if magnitude >= EVENT_HORIZON {
            // strong pull: deterministic fall toward the mass
            octant

        } else if (fast_random_range(1000) as f32) < fuzz * 1000.0 {
            // medium pull: fuzziness occasionally rotates to a neighboring octant
            if fast_random_range(2) == 0 { (octant + 7) % 8 } else { (octant + 1) % 8 }

        } else {
            octant
        }
    };

    
    let rdata = RotationData::new(rotation);
    
    match simulation[index] {
        Atom::Sand => {
            // Rule 1: Gravity
            if simulation[rdata.rotated_index(index, 0)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_s(index, &rdata)] = Atom::Sand;
                move_filled_cell(index, index_s(index, &rdata), filled_indices, cell_to_vec_index)

            // Rules 2 & 3: Gravity with spreading - sand slides diagonally into empty space
            } else if simulation[index_sw(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_sw(index, &rdata)] = Atom::Sand;
                move_filled_cell(index, index_sw(index, &rdata), filled_indices, cell_to_vec_index)
                
            } else if simulation[index_se(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_se(index, &rdata)] = Atom::Sand;
                move_filled_cell(index, index_se(index, &rdata), filled_indices, cell_to_vec_index)

            // Rule 4: Density - sand sinks through water (25% chance)
            } else if fast_random_range(4) == 0 {
                if simulation[index_s(index, &rdata)] == Atom::Water || simulation[index_s(index, &rdata)] == Atom::EastWater || simulation[index_s(index, &rdata)] == Atom::WestWater {
                    let target = simulation[index_s(index, &rdata)];
                    simulation[index] = target;
                    simulation[index_s(index, &rdata)] = Atom::Sand;
                    if target != Atom::Water {
                        move_fast_cell(index_s(index, &rdata), index, filled_indices_fast, cell_to_vec_index_fast)
                    }
                }

            // Rules 5 & 6: Density with spreading - sand sinks through water diagonally (33% chance, 50/50 direction)
            // direction choice is required here, despite not being used elsewhere, because the 33% chance mechanic causes a massive west-movement bias without it
            } else if fast_random_range(3) == 0 {
                if fast_random_range(2) == 0 {
                    // Try southwest diagonal
                    if simulation[index_sw(index, &rdata)] == Atom::Water || simulation[index_sw(index, &rdata)] == Atom::EastWater || simulation[index_sw(index, &rdata)] == Atom::WestWater {
                        let target = simulation[index_sw(index, &rdata)];
                        simulation[index] = target;
                        simulation[index_sw(index, &rdata)] = Atom::Sand;
                        if target != Atom::Water {
                            move_fast_cell(index_sw(index, &rdata), index, filled_indices_fast, cell_to_vec_index_fast)
                        }
                    }
                    
                } else if simulation[index_se(index, &rdata)] == Atom::Water || simulation[index_se(index, &rdata)] == Atom::EastWater || simulation[index_se(index, &rdata)] == Atom::WestWater {
                    // Try southeast diagonal
                    let target = simulation[index_se(index, &rdata)];
                    simulation[index] = target;
                    simulation[index_se(index, &rdata)] = Atom::Sand;
                    if target != Atom::Water {
                        move_fast_cell(index_se(index, &rdata), index, filled_indices_fast, cell_to_vec_index_fast)
                    }
                }
            }
        }
        Atom::Water => {
            // Rule 1: Gravity - water falls vertically into empty space below
            if simulation[index_s(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_s(index, &rdata)] = Atom::Water;
                move_filled_cell(index, index_s(index, &rdata), filled_indices, cell_to_vec_index)

            // Rules 2 & 3: Gravity with spreading - water slides diagonally into empty space
            // Becomes directional water (EastWater or WestWater) to enable faster horizontal flow
            } else if simulation[index_sw(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_sw(index, &rdata)] = Atom::WestWater;
                move_filled_cell(index, index_sw(index, &rdata), filled_indices, cell_to_vec_index);
                mark_fast_cell(index_sw(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);
                
            } else if simulation[index_se(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_se(index, &rdata)] = Atom::EastWater;
                move_filled_cell(index, index_se(index, &rdata), filled_indices, cell_to_vec_index);
                mark_fast_cell(index_se(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);

            // Rules 4 & 5: Horizontal flow - water spreads sideways when blocked below
            } else if simulation[index_w(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index, &rdata)] = Atom::WestWater;
                move_filled_cell(index, index_w(index, &rdata), filled_indices, cell_to_vec_index);
                mark_fast_cell(index_w(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);
                
            } else if simulation[index_e(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_e(index, &rdata)] = Atom::EastWater;
                move_filled_cell(index, index_e(index, &rdata), filled_indices, cell_to_vec_index);
                mark_fast_cell(index_e(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);
            }
        }
        Atom::WestWater => {
            // Water with westward momentum bias - flows faster to the west
            
            // Rule 0: Propagate westward momentum to adjacent water
            if simulation[index_e(index, &rdata)] == Atom::Water {
                simulation[index_e(index, &rdata)] = Atom::WestWater;
                mark_fast_cell(index_e(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);
            }
            
            // Rule 1: Gravity - fall vertically and become normal water (reset momentum)
            if simulation[index_s(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_s(index, &rdata)] = Atom::Water;
                move_filled_cell(index, index_s(index, &rdata), filled_indices, cell_to_vec_index);
                remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);

            // Rule 2: Gravity with spreading - slide southwest and maintain westward momentum
            } else if simulation[index_sw(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_sw(index, &rdata)] = Atom::WestWater;
                move_filled_cell(index, index_sw(index, &rdata), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_sw(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);

            // Rules 3-6: Horizontal flow - move westward across empty space, trying further distances first
            // Check 4 cells to the west
            } else if simulation[index_w(index_w(index_w(index_w(index, &rdata), &rdata), &rdata), &rdata)] == Atom::Empty && simulation[index_w(index_w(index_w(index, &rdata), &rdata), &rdata)] == Atom::Empty && simulation[index_w(index_w(index, &rdata), &rdata)] == Atom::Empty && simulation[index_w(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index_w(index_w(index_w(index, &rdata), &rdata), &rdata), &rdata)] = Atom::WestWater;
                move_filled_cell(index, index_w(index_w(index_w(index_w(index, &rdata), &rdata), &rdata), &rdata), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_w(index_w(index_w(index_w(index, &rdata), &rdata), &rdata), &rdata), filled_indices_fast, cell_to_vec_index_fast);

            // Check 3 cells to the west
            } else if simulation[index_w(index_w(index_w(index, &rdata), &rdata), &rdata)] == Atom::Empty && simulation[index_w(index_w(index, &rdata), &rdata)] == Atom::Empty && simulation[index_w(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index_w(index_w(index, &rdata), &rdata), &rdata)] = Atom::WestWater;
                move_filled_cell(index, index_w(index_w(index_w(index, &rdata), &rdata), &rdata), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_w(index_w(index_w(index, &rdata), &rdata), &rdata), filled_indices_fast, cell_to_vec_index_fast);

            // Check 2 cells to the west
            } else if simulation[index_w(index_w(index, &rdata), &rdata)] == Atom::Empty&& simulation[index_w(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index_w(index, &rdata), &rdata)] = Atom::WestWater;
                move_filled_cell(index, index_w(index_w(index, &rdata), &rdata), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_w(index_w(index, &rdata), &rdata), filled_indices_fast, cell_to_vec_index_fast);

            // Check 1 cell to the west
            } else if simulation[index_w(index, &rdata)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index, &rdata)] = Atom::WestWater;
                move_filled_cell(index, index_w(index, &rdata), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_w(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);

            // If no movement possible, revert to normal water
            } else {
                simulation[index] = Atom::Water;
                remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);
            }
        }
        Atom::EastWater => {
            // Water with eastward momentum bias - flows faster to the east
            
            // Rule 0: Propagate eastward momentum to adjacent water
            if simulation[index_w(index, &rdata)] == Atom::Water {
                simulation[index_w(index, &rdata)] = Atom::EastWater;
                mark_fast_cell(index_w(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);
            }

            {
                // Rule 1: Gravity - fall vertically and become normal water (reset momentum)
                if simulation[index_s(index, &rdata)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_s(index, &rdata)] = Atom::Water;
                    move_filled_cell(index, index_s(index, &rdata), filled_indices, cell_to_vec_index);
                    remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);

                // Rule 2: Gravity with spreading - slide southeast and maintain eastward momentum
                } else if simulation[index_se(index, &rdata)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_se(index, &rdata)] = Atom::EastWater;
                    move_filled_cell(index, index_se(index, &rdata), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_se(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);

                // Rules 3-6: Horizontal flow - move eastward across empty space, trying further distances first
                // Check 4 cells to the east
                } else if simulation[index_e(index_e(index_e(index_e(index, &rdata), &rdata), &rdata), &rdata)] == Atom::Empty && simulation[index_e(index_e(index_e(index, &rdata), &rdata), &rdata)] == Atom::Empty && simulation[index_e(index_e(index, &rdata), &rdata)] == Atom::Empty && simulation[index_e(index, &rdata)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_e(index_e(index_e(index_e(index, &rdata), &rdata), &rdata), &rdata)] = Atom::EastWater;
                    move_filled_cell(index, index_e(index_e(index_e(index_e(index, &rdata), &rdata), &rdata), &rdata), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_e(index_e(index_e(index_e(index, &rdata), &rdata), &rdata), &rdata), filled_indices_fast, cell_to_vec_index_fast);

                // Check 3 cells to the east
                } else if simulation[index_e(index_e(index_e(index, &rdata), &rdata), &rdata)] == Atom::Empty && simulation[index_e(index_e(index, &rdata), &rdata)] == Atom::Empty && simulation[index_e(index, &rdata)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_e(index_e(index_e(index, &rdata), &rdata), &rdata)] = Atom::EastWater;
                    move_filled_cell(index, index_e(index_e(index_e(index, &rdata), &rdata), &rdata), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_e(index_e(index_e(index, &rdata), &rdata), &rdata), filled_indices_fast, cell_to_vec_index_fast);

                // Check 2 cells to the east
                } else if simulation[index_e(index_e(index, &rdata), &rdata)] == Atom::Empty && simulation[index_e(index, &rdata)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_e(index_e(index, &rdata), &rdata)] = Atom::EastWater;
                    move_filled_cell(index, index_e(index_e(index, &rdata), &rdata), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_e(index_e(index, &rdata), &rdata), filled_indices_fast, cell_to_vec_index_fast);

                // Check 1 cell to the east
                } else if simulation[index_e(index, &rdata)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_e(index, &rdata)] = Atom::EastWater;
                    move_filled_cell(index, index_e(index, &rdata), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_e(index, &rdata), filled_indices_fast, cell_to_vec_index_fast);
                
                // If no movement possible, revert to normal water
                } else {
                    simulation[index] = Atom::Water;
                    remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);
                }
            }
        }
        _ => {
            println!("Attempted to update state on invalid target (matter layer).")
        }
    }
}

/*
    Helper functions for fast rule creation - return simulation array indices for neighboring cells
    These functions make it easy to write cellular automata rules by providing direct access to 
    the 8 neighboring cells (compass directions).
    
    IMPORTANT: These functions assume the simulation has a BORDER, so they don't 
    perform bounds checking. Using them on void cells will cause wrap-around bugs or out of
    bounds access.

    The master helper is get_rotated_index, which allows for checking CA rules while rotating according
    to the local gravity field.
*/

/// Returns index of cell to the northwest (upper-left)
fn index_nw(index: usize, rdata: &RotationData) -> usize {
    rdata.rotated_index(index, 3)
}

/// Returns index of cell to the north (above)
fn index_n(index: usize, rdata: &RotationData) -> usize {
    rdata.rotated_index(index, 4)
}

/// Returns index of cell to the northeast (upper-right)
fn index_ne(index: usize, rdata: &RotationData) -> usize {
    rdata.rotated_index(index, 5)
}

/// Returns index of cell to the west (left)
fn index_w(index: usize, rdata: &RotationData) -> usize {
    rdata.rotated_index(index, 2)
}

/// Returns index of cell to the east (right)
fn index_e(index: usize, rdata: &RotationData) -> usize {
    rdata.rotated_index(index, 6)
}

/// Returns index of cell to the southwest (lower-left)
fn index_sw(index: usize, rdata: &RotationData) -> usize {
    rdata.rotated_index(index, 1)
}

/// Returns index of cell to the south (below)
fn index_s(index: usize, rdata: &RotationData) -> usize {
    rdata.rotated_index(index, 0)
}

/// Returns index of cell to the southeast (lower-right)
fn index_se(index: usize, rdata: &RotationData) -> usize {
    rdata.rotated_index(index, 7)
}
