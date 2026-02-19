// external crates
use pixels::{Pixels, SurfaceTexture};

use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{Event, ElementState, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::KeyCode;
use winit::window::WindowBuilder;

// modules
mod constants;
use crate::constants::{HEIGHT,WIDTH};

mod simulation;
use crate::simulation::{Atom,draw_selected_atom,match_simulation};

mod utilities;
use crate::utilities::{get_pixel_index,get_random_fast_cell,get_random_filled_cell,get_sim_index};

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

    // these register atoms that I want to move FAST, like flowing liquids.  Fast atoms get extra passes per frame.  They use almost identical functions to the regular filled indices.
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

    for _iteration in 0..(filled_indices_fast.len() * 3) {
        if let Some(index) = get_random_fast_cell(filled_indices_fast) {
            match_simulation(index, simulation, filled_indices, cell_to_vec_index, filled_indices_fast, cell_to_vec_index_fast);
        }
    }
}