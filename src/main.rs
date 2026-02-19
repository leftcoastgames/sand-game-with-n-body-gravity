use std::time::{SystemTime, UNIX_EPOCH};
use pixels::{Pixels, SurfaceTexture};
use winit::dpi::LogicalSize;
use winit::event::{Event, ElementState, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::KeyCode;
use winit::window::WindowBuilder;
use winit::dpi::PhysicalPosition;

// TODO: make this configurable
// ALSO: seperate window size from simulation size
const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;

// create Atom enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Atom {
        Empty,
        Sand,
        Water,
        EastWater,
        WestWater,
        Void,
    }

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // track the mouse position and click state
    let mut mouse_position: PhysicalPosition<f64> = PhysicalPosition { x: 0.0, y: 0.0 };
    let mut mouse_held = false;

    // creates the window with winit and fills it with pixels
    let event_loop = EventLoop::new()?;
    let window = WindowBuilder::new()
        .with_title("Sand Game with N-Body Gravity")
        .with_inner_size(LogicalSize::new(WIDTH, HEIGHT))
        .build(&event_loop)?;
    let surface_texture = SurfaceTexture::new(WIDTH, HEIGHT, &window);
    let mut pixels = Pixels::new(WIDTH, HEIGHT, surface_texture)?;
    let mut pixel_data: Vec<u8> = vec![0; (WIDTH * HEIGHT * 4) as usize];
    
    // populates the pixels vec<u8> with an initial black screen
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let index = ((y * WIDTH + x) * 4) as usize;
            pixel_data[index] = 22;
            pixel_data[index + 1] = 22;
            pixel_data[index + 2] = 22;
            pixel_data[index + 3] = 255;
        }
    }

    // creates the logical array to store atoms, filling it with empty and then drawing void around the edges
    let mut simulation: Vec<Atom> = vec![Atom::Empty; ((WIDTH + 2) * (HEIGHT + 2)) as usize];

    for y in 0..HEIGHT + 2 {
        for x in 0..WIDTH + 2 {
            let index = (y * (WIDTH + 2) + x) as usize;
            if x == 0 {
                simulation[index] = Atom::Void;
            } else if x == WIDTH + 1 {
                simulation[index] = Atom::Void;
            } else if y == 0 {
                simulation[index] = Atom::Void;
            } else if y == HEIGHT + 1 {
                simulation[index] = Atom::Void;
            }
        }
    }

    /*
        these two vectors track our filled cells, together they are used to efficiently pick from filled cells for rule resolution and to efficiently remove cells from the rule resolution list when no longer filled

        get random filled cell: grab random entry from filled_indices, look up that index in the sim

        check if given cell is full: check cell_to_vec_index using sim index

        mark a filled cell empty: check sim index in cell_to_vec_index to get filled_indices index, swap_remove filled_indices index, update cell to vec index, and then update cell_to_vec_index for swapped element (which was the last element in filled_indices)

        add a filled cell: push sim index to filled_indices, add the filled_indices index to cell_to_vec_index using the sim index
    */
    let mut filled_indices: Vec<usize> = Vec::new();
    let mut cell_to_vec_index: Vec<Option<usize>> = vec![None; ((WIDTH + 2) * (HEIGHT + 2)) as usize];

    // these register atoms that I want to move FAST, like flowing liquids.  Fast atoms get extra passes per frame.
    let mut filled_indices_fast: Vec<usize> = Vec::new();
    let mut cell_to_vec_index_fast: Vec<Option<usize>> = vec![None; ((WIDTH + 2) * (HEIGHT + 2)) as usize];

    // for selecting atoms with the keyboard
    let mut selected_atom = Atom::Sand;
    
    // the event loop that actually does stuff
    event_loop.run(|event, elwt| {
        match event {
        // Handle all window events in one place
        Event::WindowEvent { event, .. } => {
            match event {
                // close program gracefully
                WindowEvent::CloseRequested => {
                    elwt.exit();
                }
                // fix pixels location when window resizes
                WindowEvent::Resized(size) => {
                    pixels.resize_surface(size.width, size.height).unwrap();
                }
                // render the frame in the window
                WindowEvent::RedrawRequested => {
                    pixels.frame_mut().copy_from_slice(&pixel_data);
                    pixels.render().expect("Render failed");
                }
                // capture mouse position
                WindowEvent::CursorMoved { position, .. } => {
                    mouse_position = position;
                    if mouse_held == true {
                        draw_selected_atom(&mouse_position, &mut simulation, &mut cell_to_vec_index, &mut filled_indices, &selected_atom);
                    }
                }
                WindowEvent::MouseInput { state, .. } => {
                    if state == ElementState::Pressed {
                        draw_selected_atom(&mouse_position, &mut simulation, &mut cell_to_vec_index, &mut filled_indices, &selected_atom);
                        mouse_held = true
                    } else {
                        mouse_held = false
                    }
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if event.state == ElementState::Pressed {
                        match event.physical_key {
                            winit::keyboard::PhysicalKey::Code(KeyCode::Digit1) => {
                                selected_atom = Atom::Sand
                            }
                            winit::keyboard::PhysicalKey::Code(KeyCode::Digit2) => {
                                selected_atom = Atom::Water
                            }
                            _ => {}
                        }
                    }
                }
                // Other window events go here
                _ => {}
            }
        }
        
        // updates the game state then tells winit to redraw as fast as possible
        Event::AboutToWait => {
            update_state(&mut simulation, &mut filled_indices, &mut cell_to_vec_index, &mut filled_indices_fast, &mut cell_to_vec_index_fast);
            update_pixels(&mut simulation, &mut pixel_data);
            window.request_redraw();       
        }
        
        _ => (),
    }

        })?;
        
        Ok(())
}

fn draw_selected_atom(position: &PhysicalPosition<f64>, simulation: &mut Vec<Atom>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices: &mut Vec<usize>, selected_atom: &Atom) {    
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

/*
    these two helper functions make it easier to use x and y coordinates to manipulate the cells.  Just pass in the same x and y coordinates to each of these functions and you'll get the correct index for the flat Vec<Atom>/Vec<u8> for the simulation or the pixel_data, respectively.  The pattern looks like this:
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let index = get_sim_index(x, y)
            (your code here, using index)
        }
    }
*/
fn get_sim_index(x: u32, y: u32) -> usize {
    ((y + 1) * (WIDTH + 2) + (x + 1)) as usize
}

fn get_pixel_index(x: u32, y: u32) -> usize {
    ((y * WIDTH + x) * 4) as usize
}

// mark empty cell as filled
fn mark_filled_cell(sim_index: usize, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>) {
    // don't add if already filled
    if cell_to_vec_index[sim_index].is_some() {
        return;
    }
    
    // add to filled_indices and record position
    cell_to_vec_index[sim_index] = Some(filled_indices.len());
    filled_indices.push(sim_index);
}

// mark filled cell as empty
fn mark_empty_cell(sim_index: usize, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>) {
    // get position in filled_indices, skip operation if already empty
    let index = match cell_to_vec_index[sim_index] {
        Some(x) => x,
        None => return,
    };
    
    // remove using swap_remove
    filled_indices.swap_remove(index);
    cell_to_vec_index[sim_index] = None;
    
    // update the cell that got swapped in
    if index < filled_indices.len() {
        let swapped_sim_index = filled_indices[index];
        cell_to_vec_index[swapped_sim_index] = Some(index);
    }
}

// move a filled cell in the vec index
fn move_filled_cell(from: usize, to: usize, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>) {
    mark_empty_cell(from, filled_indices, cell_to_vec_index);
    mark_filled_cell(to, filled_indices, cell_to_vec_index);
}

// add a cell to fast list
fn mark_fast_cell(sim_index: usize, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    // don't add if already fast
    if cell_to_vec_index_fast[sim_index].is_some() {
        return;
    }
    
    // add to filled_indices_fast and record position
    cell_to_vec_index_fast[sim_index] = Some(filled_indices_fast.len());
    filled_indices_fast.push(sim_index);
}

// remove cell from fast list
fn remove_fast_cell(sim_index: usize, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    // get position in filled_indices_fast, skip operation if already empty
    let index = match cell_to_vec_index_fast[sim_index] {
        Some(x) => x,
        None => return,
    };
    
    // remove using swap_remove
    filled_indices_fast.swap_remove(index);
    cell_to_vec_index_fast[sim_index] = None;
    
    // update the cell that got swapped in
    if index < filled_indices_fast.len() {
        let swapped_sim_index = filled_indices_fast[index];
        cell_to_vec_index_fast[swapped_sim_index] = Some(index);
    }
}

// swap a fast cell in the vec index
fn move_fast_cell(from: usize, to: usize, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    remove_fast_cell(from, filled_indices_fast, cell_to_vec_index_fast);
    mark_fast_cell(to, filled_indices_fast, cell_to_vec_index_fast);
}

// get a random filled cell
fn get_random_filled_cell(filled_indices: &Vec<usize>) -> Option<usize> {
    if filled_indices.is_empty() {
        return None;
    }
    
    // time based random number generation and index generation
    let random_number = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos();
    let random_filled_index = (random_number as usize) % filled_indices.len();
    
    Some(filled_indices[random_filled_index])
}

// get a random fast cell
fn get_random_fast_cell(filled_indices_fast: &mut Vec<usize>) -> Option<usize> {
    if filled_indices_fast.is_empty() {
        return None;
    }
    
    // time based random number generation and index generation
    let random_number = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos();
    let random_fast_index = (random_number as usize) % filled_indices_fast.len();
    
    Some(filled_indices_fast[random_fast_index])
}

// check if a cell is filled
fn is_filled(sim_index: usize, cell_to_vec_index: &Vec<Option<usize>>) -> bool {
    cell_to_vec_index[sim_index].is_some()
}

// updates pixel buffer with simulation view
fn update_pixels(simulation: &mut Vec<Atom>, pixel_data: &mut Vec<u8>) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let sim_index = get_sim_index(x, y);
            let pixel_index = get_pixel_index(x, y);
            match simulation[sim_index] {
                Atom::Empty => {
                    pixel_data[pixel_index] = 22;
                    pixel_data[pixel_index + 1] = 22;
                    pixel_data[pixel_index + 2] = 22;
                    pixel_data[pixel_index + 3] = 255;
                },
                Atom::Sand => {
                    pixel_data[pixel_index] = 190;
                    pixel_data[pixel_index + 1] = 160;
                    pixel_data[pixel_index + 2] = 110;
                    pixel_data[pixel_index + 3] = 255;
                },
                Atom::Water => {
                    pixel_data[pixel_index] = 70;
                    pixel_data[pixel_index + 1] = 110;
                    pixel_data[pixel_index + 2] = 150;
                    pixel_data[pixel_index + 3] = 255;
                },
                Atom::EastWater => {
                    pixel_data[pixel_index] = 200;
                    pixel_data[pixel_index + 1] = 200;
                    pixel_data[pixel_index + 2] = 250;
                    pixel_data[pixel_index + 3] = 255;
                },
                Atom::WestWater => {
                    pixel_data[pixel_index] = 200;
                    pixel_data[pixel_index + 1] = 200;
                    pixel_data[pixel_index + 2] = 250;
                    pixel_data[pixel_index + 3] = 255;
                }
                Atom::Void => {
                    pixel_data[pixel_index] = 60;
                    pixel_data[pixel_index + 1] = 30;
                    pixel_data[pixel_index + 2] = 60;
                    pixel_data[pixel_index + 3] = 255;
                },
            }
        }
    }
}

fn update_state(simulation: &mut Vec<Atom>, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    for _iteration in 0..filled_indices.len() {
        if let Some(index) = get_random_filled_cell(filled_indices){
            match_simulation(index, simulation, filled_indices, cell_to_vec_index, filled_indices_fast, cell_to_vec_index_fast);
        }
    }

    for _iteration in 0..(filled_indices_fast.len() * 2) {
        if let Some(index) = get_random_fast_cell(filled_indices_fast) {
            match_simulation(index, simulation, filled_indices, cell_to_vec_index, filled_indices_fast, cell_to_vec_index_fast);
        }
    }
}

fn match_simulation(index: usize, simulation: &mut Vec<Atom>, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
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

                    // rule 4: check if water below, swap
                    } else if simulation[index_s(index)] == Atom::Water {
                        simulation[index] = Atom::Water;
                        simulation[index_s(index)] = Atom::Sand;

                    // rules 5 & 6: check if water diagonally below, swap
                    } else if simulation[index_sw(index)] == Atom::Water {
                        simulation[index] = Atom::Water;
                        simulation[index_sw(index)] = Atom::Sand;
                        
                    } else if simulation[index_se(index)] == Atom::Water {
                        simulation[index] = Atom::Water;
                        simulation[index_se(index)] = Atom::Sand;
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
                    // rule 1: check directly below, swap if empty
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
                    // rule 1: check directly below, swap if empty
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