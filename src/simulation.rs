//! The atom rules — sand, water, gravitons, and the spacetime layer's update pass.
//! Produces: Atom, GravitonData, the rotation index helpers, and the per-cell rule matches (match_simulation / match_spacetime).
//! Consumes: constants (borders, thresholds), utilities (index math, random, cell tracking), winit's PhysicalPosition.
use winit::dpi::PhysicalPosition;

use crate::constants::{BORDER,MAGNITUDE_THRESHOLD,EVENT_HORIZON,GRAVITON_FALLOFF,GRAVITON_MINIMUM,HEIGHT,WIDTH};

use crate::utilities::{direction_to_dx,direction_to_dy,vector_to_direction,mark_spacetime_cell, remove_spacetime_cell,is_filled,move_fast_cell,move_filled_cell,mark_fast_cell,remove_fast_cell,get_sim_index,mark_filled_cell,fast_random_range,has_graviton};

/// Atom types that can exist in the simulation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Atom {
    Empty,
    Sand,
    Water,
    EastWater,
    WestWater,
    Graviton,
    Void,
}

/// The eight neighbor offsets for rotation logic — one step per 45° clockwise.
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

/// A graviton's payload: its pull magnitude and its tilt direction.
#[derive(Clone, Copy)]
pub struct GravitonData {
    pub magnitude: u8,  // 0 - 255, higher is more gravity
    pub direction: Option<u8>,  // 1 per 45 degree clockwise rotation, 0 is south
}

/// Draws the selected atom at the mouse position if the cell is empty
/// also draws a graviton at the same index on the spacetime layer
pub fn draw_selected_atom(position: &PhysicalPosition<f64>, simulation: &mut Vec<Atom>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices: &mut Vec<usize>, selected_atom: &Atom, spacetime: &mut Vec<Atom>, spacetime_indices: &mut Vec<usize>, spacetime_vec_index: &mut Vec<Option<usize>>, spacetime_data: &mut Vec<GravitonData>) {    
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

            // check if a graviton exists on the spacetime layer
            if !has_graviton(sim_index, spacetime_vec_index) {

                // create graviton with starting parameters at this position
                mark_spacetime_cell(sim_index, spacetime_indices, spacetime_vec_index, spacetime_data);
                spacetime[sim_index] = Atom::Graviton;
            }
        }
    }
}

/// Processes all cellular automata rules for the atom at the given index
/// This is the core simulation update function that applies movement rules
/// based on the atom type and neighboring cells
pub fn match_simulation(index: usize, simulation: &mut Vec<Atom>, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>, spacetime_vec_index: &mut Vec<Option<usize>>, spacetime_data: &mut Vec<GravitonData>) {
    // Extract rotation once at the start
    let rotation = if let Some(vec_idx) = spacetime_vec_index[index] {
        let graviton_data = spacetime_data[vec_idx];
        let magnitude = graviton_data.magnitude;
        let base_direction = graviton_data.direction.unwrap_or(fast_random_range(8) as u8);
        
        // Low magnitude: completely random
        if magnitude < MAGNITUDE_THRESHOLD {
            fast_random_range(8) as u8

        // Medium magnitude: biased toward base direction
        } else if magnitude < EVENT_HORIZON {
            if fast_random_range(10) < 5 {
                base_direction
            } else {
                fast_random_range(8) as u8
            }

        // High magnitude: deterministic
        } else {
            base_direction
        }
    } else {
        fast_random_range(8) as u8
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

            // Rules 5 & 6: density with spreading — sand sinks through water diagonally (33% chance, 50/50 direction; the coin is required or the 33% mechanic biases west hard)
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

            // Rules 2 & 3: gravity with spreading — water slides diagonally into empty space, becoming directional (East/West) for faster horizontal flow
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

            // Rules 3-6: horizontal flow — move westward across empty space, trying further distances first (up to 4 cells)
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

                // Rules 3-6: horizontal flow — move eastward across empty space, trying further distances first (up to 4 cells)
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

/// The spacetime layer's per-cell pass: gravitons sense nearby matter and kin, then re-aim down the local gravity slope.
pub fn match_spacetime(index: usize, simulation: &mut Vec<Atom>, spacetime: &mut Vec<Atom>, spacetime_indices: &mut Vec<usize>, spacetime_vec_index: &mut Vec<Option<usize>>, spacetime_data: &mut Vec<GravitonData>) {
    // Extract rotation once at the start
    let rotation = if let Some(vec_idx) = spacetime_vec_index[index] {
        spacetime_data[vec_idx].direction.unwrap_or(fast_random_range(8) as u8)
    } else {
        fast_random_range(8) as u8
    };
    
    let rdata = RotationData::new(rotation);
    
    match spacetime[index] {
        Atom::Graviton => {
            // before checking rules, get data
            let vec_index: usize = spacetime_vec_index[index].unwrap();
            let mut magnitude: u8 = 0;

            // step 1: graviton looks for matter in its own cell — +39 if yes
            if simulation[index] != Atom::Empty && simulation[index] != Atom::Void {
                magnitude = magnitude.saturating_add(39)
            }

            // step 2: graviton looks for matter in surrounding cells — +27 per yes
            for cell in adjacent_cells(index, &rdata) {
                if simulation[cell] != Atom::Empty && simulation[cell] != Atom::Void {
                    magnitude = magnitude.saturating_add(27)
                }
            }

            // step 3: graviton reads the strength of surrounding gravitons — never weaker than the strongest neighbor minus the falloff
            for cell in adjacent_cells(index, &rdata) {
                if spacetime[cell] == Atom::Graviton {
                    let vec_index = spacetime_vec_index[cell];
                    if magnitude < (spacetime_data[vec_index.unwrap()].magnitude) - GRAVITON_FALLOFF {
                        magnitude = (spacetime_data[vec_index.unwrap()].magnitude) - GRAVITON_FALLOFF;
                    }
                }
            }

            // step 4: die if too weak
            if magnitude < GRAVITON_MINIMUM {
                spacetime[index] = Atom::Empty;
                remove_spacetime_cell(index, spacetime_indices, spacetime_vec_index, spacetime_data);
                return;
            }

            // step 5: set calculated magnitude to self
            spacetime_data[vec_index].magnitude = magnitude;

            // step 6: set direction toward the local slope maximum — the weighted-average setup
            let mut dx: i16 = 0;
            let mut dy: i16 = 0;

            // calculate the neighbor slope as a weighted average — only neighbors stronger than self count
            for cell in adjacent_cells(index, &rdata) {
                if spacetime[cell] == Atom::Graviton {
                    let neighbor_vec_index = spacetime_vec_index[cell];
                    let neighbor_magnitude = spacetime_data[neighbor_vec_index.unwrap()].magnitude;

                    if neighbor_magnitude > magnitude {
                        let weight = (neighbor_magnitude - magnitude) as i16;
                        dx -= direction_to_dx(cell, index) * weight;
                        dy -= direction_to_dy(cell, index) * weight;
                    }
                }
            }

            // set the direction
            let direction = vector_to_direction(dx, dy);

            // if the direction isn't None, propogate it to all neighbors who have no direction
            if direction != None {
                // propogate direction to self
                spacetime_data[vec_index].direction = direction;
                for cell in adjacent_cells(index, &rdata) {
                    if spacetime[cell] == Atom::Graviton {
                        let neighbor_vec_index = spacetime_vec_index[cell].unwrap();
                        if spacetime_data[neighbor_vec_index].direction == None {
                            spacetime_data[neighbor_vec_index].direction = direction;
                        }
                    }
                }
            }
            

            // step 7: reproduce if strong enough
            for cell in adjacent_cells(index, &rdata) {
                if spacetime[cell] == Atom::Empty {
                    spacetime[cell] = Atom::Graviton;
                    mark_spacetime_cell(cell, spacetime_indices, spacetime_vec_index, spacetime_data);          

                    // overwrite default spacetime data values          
                    let new_vec_index = spacetime_vec_index[cell].unwrap();
                    spacetime_data[new_vec_index].magnitude = magnitude - GRAVITON_FALLOFF;
                    spacetime_data[new_vec_index].direction = direction;
                }
            }
        }
        _ => {
            println!("Attempted to update state on invalid target (spacetime layer).")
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
    to local spacetime.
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

/// returns an iterable list of all adjacent cells
fn adjacent_cells(index: usize, rdata: &RotationData) -> [usize; 8] {
    [
        index_nw(index, rdata),
        index_n(index, rdata),
        index_ne(index, rdata),
        index_w(index, rdata),
        index_e(index, rdata),
        index_sw(index, rdata),
        index_s(index, rdata),
        index_se(index, rdata),
    ]
}