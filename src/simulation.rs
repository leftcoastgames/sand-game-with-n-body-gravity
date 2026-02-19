use std::time::{SystemTime, UNIX_EPOCH};

use winit::dpi::PhysicalPosition;

use crate::constants::HEIGHT;
use crate::constants::WIDTH;

use crate::utilities::{is_filled,move_fast_cell,move_filled_cell,mark_fast_cell,remove_fast_cell,get_sim_index,mark_filled_cell,};

// create Atom enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Atom {
        Empty,
        Sand,
        Water,
        EastWater,
        WestWater,
        Void,
    }

pub fn draw_selected_atom(position: &PhysicalPosition<f64>, simulation: &mut Vec<Atom>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices: &mut Vec<usize>, selected_atom: &Atom) {    
    // get mouse position
    let x = position.x.round();
    let y = position.y.round();

    // check bounds
    if x >= 0.0 && y >= 0.0 && x < WIDTH as f64 && y < HEIGHT as f64 {
        // check that cell is empty
        let sim_index = get_sim_index(x as u32, y as u32);
        if !is_filled(sim_index, cell_to_vec_index) {
            // create selected atom
            simulation[sim_index] = *selected_atom;
            mark_filled_cell(sim_index, filled_indices, cell_to_vec_index);
        }
    }
}

pub fn match_simulation(index: usize, simulation: &mut Vec<Atom>, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
            match simulation[index] {
                Atom::Sand => {
                    // rule 1: check directly below, swap if empty
                    if simulation[index_s(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_s(index)] = Atom::Sand;
                        move_filled_cell(index, index_s(index), filled_indices, cell_to_vec_index)

                    // rules 2 and 3: check diagonally below, swap if empty
                    } else if simulation[index_sw(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_sw(index)] = Atom::Sand;
                        move_filled_cell(index, index_sw(index), filled_indices, cell_to_vec_index)
                        
                    } else if simulation[index_se(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_se(index)] = Atom::Sand;
                        move_filled_cell(index, index_se(index), filled_indices, cell_to_vec_index)

                    // rule 4: check if water below, swap if empty, 1/4 chance, selectively update fast index
                    } else if SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos() % 3 == 0 {
                        if simulation[index_s(index)] == Atom::Water || simulation[index_s(index)] == Atom::EastWater || simulation[index_s(index)] == Atom::WestWater {
                            let target = simulation[index_s(index)];
                            simulation[index] = target;
                            simulation[index_s(index)] = Atom::Sand;
                            if target != Atom::Water {
                                move_fast_cell(index_s(index), index, filled_indices_fast, cell_to_vec_index_fast)
                            }
                        }

                    // rules 5 & 6: check if water diagonally below, swap if empty, 1/3 chance of happening, 50/50 directional selection (necessary because west-bias is very strong between these two rules), selectively update fast cell
                    } else if SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos() % 3 == 0 {
                        if SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos() % 2 == 0 {
                            if simulation[index_sw(index)] == Atom::Water || simulation[index_sw(index)] == Atom::EastWater || simulation[index_sw(index)] == Atom::WestWater {
                                let target = simulation[index_sw(index)];
                                simulation[index] = target;
                                simulation[index_sw(index)] = Atom::Sand;
                                if target != Atom::Water {
                                move_fast_cell(index_sw(index), index, filled_indices_fast, cell_to_vec_index_fast)
                                }
                            }
                            
                        } else if simulation[index_se(index)] == Atom::Water || simulation[index_se(index)] == Atom::EastWater || simulation[index_se(index)] == Atom::WestWater {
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
                    // rule 1: check directly below, swap if empty
                    if simulation[index_s(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_s(index)] = Atom::Water;
                        move_filled_cell(index, index_s(index), filled_indices, cell_to_vec_index)

                    // rules 2 and 3: check diagonally below, swap if empty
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

                    // rules 8 & 9: check the sides, move if empty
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
                    // rule 0: turn water eastward into westwater
                    if simulation[index_e(index)] == Atom::Water {
                        simulation[index_e(index)] = Atom::WestWater;
                        mark_fast_cell(index_e(index), filled_indices_fast, cell_to_vec_index_fast);
                    }
                    // rule 1: check directly below, swap if empty and become normal water
                    if simulation[index_s(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_s(index)] = Atom::Water;
                        move_filled_cell(index, index_s(index), filled_indices, cell_to_vec_index);
                        remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);

                    // rules 2: check diagonally below, swap if empty
                    } else if simulation[index_sw(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_sw(index)] = Atom::WestWater;
                        move_filled_cell(index, index_sw(index), filled_indices, cell_to_vec_index);
                        move_fast_cell(index, index_sw(index), filled_indices_fast, cell_to_vec_index_fast);

                    // rule 3: check the far far far side, move if empty
                    } else if simulation[index_w(index_w(index_w(index_w(index))))] == Atom::Empty && simulation[index_w(index_w(index_w(index)))] == Atom::Empty && simulation[index_w(index_w(index))] == Atom::Empty && simulation[index_w(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_w(index_w(index_w(index_w(index))))] = Atom::WestWater;
                        move_filled_cell(index, index_w(index_w(index_w(index_w(index)))), filled_indices, cell_to_vec_index);
                        move_fast_cell(index, index_w(index_w(index_w(index_w(index)))), filled_indices_fast, cell_to_vec_index_fast);

                    // rule 4: check the far far side, move if empty
                    } else if simulation[index_w(index_w(index_w(index)))] == Atom::Empty && simulation[index_w(index_w(index))] == Atom::Empty && simulation[index_w(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_w(index_w(index_w(index)))] = Atom::WestWater;
                        move_filled_cell(index, index_w(index_w(index_w(index))), filled_indices, cell_to_vec_index);
                        move_fast_cell(index, index_w(index_w(index_w(index))), filled_indices_fast, cell_to_vec_index_fast);

                    // rule 5: check the far side, move if empty
                    } else if simulation[index_w(index_w(index))] == Atom::Empty&& simulation[index_w(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_w(index_w(index))] = Atom::WestWater;
                        move_filled_cell(index, index_w(index_w(index)), filled_indices, cell_to_vec_index);
                        move_fast_cell(index, index_w(index_w(index)), filled_indices_fast, cell_to_vec_index_fast);

                    // rule 6: check the side, move if empty
                    } else if simulation[index_w(index)] == Atom::Empty {
                        simulation[index] = Atom::Empty;
                        simulation[index_w(index)] = Atom::WestWater;
                        move_filled_cell(index, index_w(index), filled_indices, cell_to_vec_index);
                        move_fast_cell(index, index_w(index), filled_indices_fast, cell_to_vec_index_fast);

                    // if no match found, become regular water
                    } else {
                        simulation[index] = Atom::Water;
                        remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);
                    }
                }
                Atom::EastWater => {
                    // rule 0: turn water west into eastwater
                    if simulation[index_w(index)] == Atom::Water {
                        simulation[index_w(index)] = Atom::EastWater;
                        mark_fast_cell(index_w(index), filled_indices_fast, cell_to_vec_index_fast);
                    }

                    {
                        // rule 1: check directly below, swap if empty and become normal water
                        if simulation[index_s(index)] == Atom::Empty {
                            simulation[index] = Atom::Empty;
                            simulation[index_s(index)] = Atom::Water;
                            move_filled_cell(index, index_s(index), filled_indices, cell_to_vec_index);
                            remove_fast_cell(index, filled_indices_fast, cell_to_vec_index_fast);

                        // rule 2: check diagonally below, swap if empty                        
                        } else if simulation[index_se(index)] == Atom::Empty {
                            simulation[index] = Atom::Empty;
                            simulation[index_se(index)] = Atom::EastWater;
                            move_filled_cell(index, index_se(index), filled_indices, cell_to_vec_index);
                            move_fast_cell(index, index_se(index), filled_indices_fast, cell_to_vec_index_fast);

                        // rule 3: check the  far far side, move if empty                        
                        } else if simulation[index_e(index_e(index_e(index_e(index))))] == Atom::Empty && simulation[index_e(index_e(index_e(index)))] == Atom::Empty && simulation[index_e(index_e(index))] == Atom::Empty && simulation[index_e(index)] == Atom::Empty {
                            simulation[index] = Atom::Empty;
                            simulation[index_e(index_e(index_e(index_e(index))))] = Atom::EastWater;
                            move_filled_cell(index, index_e(index_e(index_e(index_e(index)))), filled_indices, cell_to_vec_index);
                            move_fast_cell(index, index_e(index_e(index_e(index_e(index)))), filled_indices_fast, cell_to_vec_index_fast);

                        // rule 4: check the far far side, move if empty                        
                        } else if simulation[index_e(index_e(index_e(index)))] == Atom::Empty && simulation[index_e(index_e(index))] == Atom::Empty && simulation[index_e(index)] == Atom::Empty {
                            simulation[index] = Atom::Empty;
                            simulation[index_e(index_e(index_e(index)))] = Atom::EastWater;
                            move_filled_cell(index, index_e(index_e(index_e(index))), filled_indices, cell_to_vec_index);
                            move_fast_cell(index, index_e(index_e(index_e(index))), filled_indices_fast, cell_to_vec_index_fast);

                        // rule 5: check the far sides, move if empty                        
                        } else if simulation[index_e(index_e(index))] == Atom::Empty && simulation[index_e(index)] == Atom::Empty {
                            simulation[index] = Atom::Empty;
                            simulation[index_e(index_e(index))] = Atom::EastWater;
                            move_filled_cell(index, index_e(index_e(index)), filled_indices, cell_to_vec_index);
                            move_fast_cell(index, index_e(index_e(index)), filled_indices_fast, cell_to_vec_index_fast);

                        // rule 6: check the sides, move if empty
                        } else if simulation[index_e(index)] == Atom::Empty {
                            simulation[index] = Atom::Empty;
                            simulation[index_e(index)] = Atom::EastWater;
                            move_filled_cell(index, index_e(index), filled_indices, cell_to_vec_index);
                            move_fast_cell(index, index_e(index), filled_indices_fast, cell_to_vec_index_fast);
                        
                        // if no match found, become regular water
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
    Helper functions for fast rule creation, only use these on the simulation Vec<u8>
*/

fn index_nw(index: usize) -> usize {
    index - (WIDTH + 3) as usize
}

fn index_n(index: usize) -> usize {
    index - (WIDTH + 2) as usize
}

fn index_ne(index: usize) -> usize {
    index - (WIDTH + 1) as usize
}

fn index_w(index: usize) -> usize {
    index - 1 as usize
}

fn index_e(index: usize) -> usize {
    index + 1 as usize
}

fn index_sw(index: usize) -> usize {
    index + (WIDTH + 1) as usize
}

fn index_s(index: usize) -> usize {
    index + (WIDTH + 2) as usize
}

fn index_se(index: usize) -> usize {
    index + (WIDTH + 3) as usize
}