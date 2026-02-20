use std::time::{SystemTime, UNIX_EPOCH};

use winit::dpi::PhysicalPosition;

use crate::constants::HEIGHT;
use crate::constants::WIDTH;

use crate::utilities::{is_filled,move_fast_cell,move_filled_cell,mark_fast_cell,remove_fast_cell,get_sim_index,mark_filled_cell,};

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
pub fn match_simulation(index: usize, simulation: &mut Vec<Atom>, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    match simulation[index] {
        Atom::Sand => {
            // Rule 1: Gravity - sand falls vertically into empty space below
            if simulation[index_s(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_s(index)] = Atom::Sand;
                move_filled_cell(index, index_s(index), filled_indices, cell_to_vec_index)

            // Rules 2 & 3: Gravity with spreading - sand slides diagonally into empty space
            } else if simulation[index_sw(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_sw(index)] = Atom::Sand;
                move_filled_cell(index, index_sw(index), filled_indices, cell_to_vec_index)
                
            } else if simulation[index_se(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_se(index)] = Atom::Sand;
                move_filled_cell(index, index_se(index), filled_indices, cell_to_vec_index)

            // Rule 4: Density - sand sinks through water (33% chance)
            } else if SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos() % 3 == 0 {
                if simulation[index_s(index)] == Atom::Water || simulation[index_s(index)] == Atom::EastWater || simulation[index_s(index)] == Atom::WestWater {
                    let target = simulation[index_s(index)];
                    simulation[index] = target;
                    simulation[index_s(index)] = Atom::Sand;
                    if target != Atom::Water {
                        move_fast_cell(index_s(index), index, filled_indices_fast, cell_to_vec_index_fast)
                    }
                }

            // Rules 5 & 6: Density with spreading - sand sinks through water diagonally (33% chance, 50/50 direction)
            // direction choice is required here, despite not being used elsewhere, because the 33% chance mechanic causes a massive west-movement bias without it
            } else if SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos() % 3 == 0 {
                if SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos() % 2 == 0 {
                    // Try southwest diagonal
                    if simulation[index_sw(index)] == Atom::Water || simulation[index_sw(index)] == Atom::EastWater || simulation[index_sw(index)] == Atom::WestWater {
                        let target = simulation[index_sw(index)];
                        simulation[index] = target;
                        simulation[index_sw(index)] = Atom::Sand;
                        if target != Atom::Water {
                            move_fast_cell(index_sw(index), index, filled_indices_fast, cell_to_vec_index_fast)
                        }
                    }
                    
                } else if simulation[index_se(index)] == Atom::Water || simulation[index_se(index)] == Atom::EastWater || simulation[index_se(index)] == Atom::WestWater {
                    // Try southeast diagonal
                    let target = simulation[index_se(index)];
                    simulation[index] = target;
                    simulation[index_se(index)] = Atom::Sand;
                    if target != Atom::Water {
                        move_fast_cell(index_se(index), index, filled_indices_fast, cell_to_vec_index_fast)
                    }
                }
            }
        }
        Atom::Water => {
            // Rule 1: Gravity - water falls vertically into empty space below
            if simulation[index_s(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_s(index)] = Atom::Water;
                move_filled_cell(index, index_s(index), filled_indices, cell_to_vec_index)

            // Rules 2 & 3: Gravity with spreading - water slides diagonally into empty space
            // Becomes directional water (EastWater or WestWater) to enable faster horizontal flow
            } else if simulation[index_sw(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_sw(index)] = Atom::WestWater;
                move_filled_cell(index, index_sw(index), filled_indices, cell_to_vec_index);
                mark_fast_cell(index_sw(index), filled_indices_fast, cell_to_vec_index_fast);
                
            } else if simulation[index_se(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_se(index)] = Atom::EastWater;
                move_filled_cell(index, index_se(index), filled_indices, cell_to_vec_index);
                mark_fast_cell(index_se(index), filled_indices_fast, cell_to_vec_index_fast);

            // Rules 4 & 5: Horizontal flow - water spreads sideways when blocked below
            } else if simulation[index_w(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index)] = Atom::WestWater;
                move_filled_cell(index, index_w(index), filled_indices, cell_to_vec_index);
                mark_fast_cell(index_w(index), filled_indices_fast, cell_to_vec_index_fast);
                
            } else if simulation[index_e(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_e(index)] = Atom::EastWater;
                move_filled_cell(index, index_e(index), filled_indices, cell_to_vec_index);
                mark_fast_cell(index_e(index), filled_indices_fast, cell_to_vec_index_fast);
            }
        }
        Atom::WestWater => {
            // Water with westward momentum bias - flows faster to the west
            
            // Rule 0: Propagate westward momentum to adjacent water
            if simulation[index_e(index)] == Atom::Water {
                simulation[index_e(index)] = Atom::WestWater;
                mark_fast_cell(index_e(index), filled_indices_fast, cell_to_vec_index_fast);
            }
            
            // Rule 1: Gravity - fall vertically and become normal water (reset momentum)
            if simulation[index_s(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_s(index)] = Atom::Water;
                move_filled_cell(index, index_s(index), filled_indices, cell_to_vec_index);
                remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);

            // Rule 2: Gravity with spreading - slide southwest and maintain westward momentum
            } else if simulation[index_sw(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_sw(index)] = Atom::WestWater;
                move_filled_cell(index, index_sw(index), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_sw(index), filled_indices_fast, cell_to_vec_index_fast);

            // Rules 3-6: Horizontal flow - move westward across empty space, trying further distances first
            // Check 4 cells to the west
            } else if simulation[index_w(index_w(index_w(index_w(index))))] == Atom::Empty && simulation[index_w(index_w(index_w(index)))] == Atom::Empty && simulation[index_w(index_w(index))] == Atom::Empty && simulation[index_w(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index_w(index_w(index_w(index))))] = Atom::WestWater;
                move_filled_cell(index, index_w(index_w(index_w(index_w(index)))), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_w(index_w(index_w(index_w(index)))), filled_indices_fast, cell_to_vec_index_fast);

            // Check 3 cells to the west
            } else if simulation[index_w(index_w(index_w(index)))] == Atom::Empty && simulation[index_w(index_w(index))] == Atom::Empty && simulation[index_w(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index_w(index_w(index)))] = Atom::WestWater;
                move_filled_cell(index, index_w(index_w(index_w(index))), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_w(index_w(index_w(index))), filled_indices_fast, cell_to_vec_index_fast);

            // Check 2 cells to the west
            } else if simulation[index_w(index_w(index))] == Atom::Empty&& simulation[index_w(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index_w(index))] = Atom::WestWater;
                move_filled_cell(index, index_w(index_w(index)), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_w(index_w(index)), filled_indices_fast, cell_to_vec_index_fast);

            // Check 1 cell to the west
            } else if simulation[index_w(index)] == Atom::Empty {
                simulation[index] = Atom::Empty;
                simulation[index_w(index)] = Atom::WestWater;
                move_filled_cell(index, index_w(index), filled_indices, cell_to_vec_index);
                move_fast_cell(index, index_w(index), filled_indices_fast, cell_to_vec_index_fast);

            // If no movement possible, revert to normal water
            } else {
                simulation[index] = Atom::Water;
                remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);
            }
        }
        Atom::EastWater => {
            // Water with eastward momentum bias - flows faster to the east
            
            // Rule 0: Propagate eastward momentum to adjacent water
            if simulation[index_w(index)] == Atom::Water {
                simulation[index_w(index)] = Atom::EastWater;
                mark_fast_cell(index_w(index), filled_indices_fast, cell_to_vec_index_fast);
            }

            {
                // Rule 1: Gravity - fall vertically and become normal water (reset momentum)
                if simulation[index_s(index)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_s(index)] = Atom::Water;
                    move_filled_cell(index, index_s(index), filled_indices, cell_to_vec_index);
                    remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);

                // Rule 2: Gravity with spreading - slide southeast and maintain eastward momentum
                } else if simulation[index_se(index)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_se(index)] = Atom::EastWater;
                    move_filled_cell(index, index_se(index), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_se(index), filled_indices_fast, cell_to_vec_index_fast);

                // Rules 3-6: Horizontal flow - move eastward across empty space, trying further distances first
                // Check 4 cells to the east
                } else if simulation[index_e(index_e(index_e(index_e(index))))] == Atom::Empty && simulation[index_e(index_e(index_e(index)))] == Atom::Empty && simulation[index_e(index_e(index))] == Atom::Empty && simulation[index_e(index)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_e(index_e(index_e(index_e(index))))] = Atom::EastWater;
                    move_filled_cell(index, index_e(index_e(index_e(index_e(index)))), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_e(index_e(index_e(index_e(index)))), filled_indices_fast, cell_to_vec_index_fast);

                // Check 3 cells to the east
                } else if simulation[index_e(index_e(index_e(index)))] == Atom::Empty && simulation[index_e(index_e(index))] == Atom::Empty && simulation[index_e(index)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_e(index_e(index_e(index)))] = Atom::EastWater;
                    move_filled_cell(index, index_e(index_e(index_e(index))), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_e(index_e(index_e(index))), filled_indices_fast, cell_to_vec_index_fast);

                // Check 2 cells to the east
                } else if simulation[index_e(index_e(index))] == Atom::Empty && simulation[index_e(index)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_e(index_e(index))] = Atom::EastWater;
                    move_filled_cell(index, index_e(index_e(index)), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_e(index_e(index)), filled_indices_fast, cell_to_vec_index_fast);

                // Check 1 cell to the east
                } else if simulation[index_e(index)] == Atom::Empty {
                    simulation[index] = Atom::Empty;
                    simulation[index_e(index)] = Atom::EastWater;
                    move_filled_cell(index, index_e(index), filled_indices, cell_to_vec_index);
                    move_fast_cell(index, index_e(index), filled_indices_fast, cell_to_vec_index_fast);
                
                // If no movement possible, revert to normal water
                } else {
                    simulation[index] = Atom::Water;
                    remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);
                }
            }
        }
        _ => {
            println!("Attempted to update state on invalid target.")
        }
    }
}

/*
    Helper functions for fast rule creation - return simulation array indices for neighboring cells
    These functions make it easy to write cellular automata rules by providing direct access to 
    the 8 neighboring cells (compass directions).
    
    IMPORTANT: These functions assume the simulation has a 1-cell void border, so they don't 
    perform bounds checking. Using them on void cells will cause wrap-around bugs or out of
    bounds access.
*/

/// Returns index of cell to the northwest (upper-left)
fn index_nw(index: usize) -> usize {
    index - (WIDTH + 3) as usize
}

/// Returns index of cell to the north (above)
fn index_n(index: usize) -> usize {
    index - (WIDTH + 2) as usize
}

/// Returns index of cell to the northeast (upper-right)
fn index_ne(index: usize) -> usize {
    index - (WIDTH + 1) as usize
}

/// Returns index of cell to the west (left)
fn index_w(index: usize) -> usize {
    index - 1 as usize
}

/// Returns index of cell to the east (right)
fn index_e(index: usize) -> usize {
    index + 1 as usize
}

/// Returns index of cell to the southwest (lower-left)
fn index_sw(index: usize) -> usize {
    index + (WIDTH + 1) as usize
}

/// Returns index of cell to the south (below)
fn index_s(index: usize) -> usize {
    index + (WIDTH + 2) as usize
}

/// Returns index of cell to the southeast (lower-right)
fn index_se(index: usize) -> usize {
    index + (WIDTH + 3) as usize
}