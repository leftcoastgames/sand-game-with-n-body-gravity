// external crates
use fontdue::Font;

use pixels::{Pixels, SurfaceTexture};

use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::KeyCode;
use winit::window::Window;

// modules
mod constants;
use crate::constants::{HEIGHT,WIDTH,BORDER};

mod simulation;
use crate::simulation::{Atom,GravitonData,draw_selected_atom,match_simulation,match_spacetime};

mod utilities;
use crate::utilities::{get_pixel_index,get_random_fast_cell,get_random_filled_cell,get_sim_index,get_random_spacetime_cell};

// the game state lives in the handler struct — winit 0.30 replaced the
// event-loop closure with ApplicationHandler, so everything the old
// closure captured becomes fields here instead.
struct Game {
    window: Option<Arc<Window>>,
    pixels: Option<Pixels<'static>>,
    mouse_position: PhysicalPosition<f64>,
    mouse_held: bool,
    debug_view: bool,
    pixel_data: Vec<u8>,
    simulation: Vec<Atom>,
    filled_indices: Vec<usize>,
    cell_to_vec_index: Vec<Option<usize>>,
    filled_indices_fast: Vec<usize>,
    cell_to_vec_index_fast: Vec<Option<usize>>,
    spacetime: Vec<Atom>,
    spacetime_indices: Vec<usize>,
    spacetime_vec_index: Vec<Option<usize>>,
    spacetime_data: Vec<GravitonData>,
    selected_atom: Atom,
}

impl ApplicationHandler for Game {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        // creates the window with winit and fills it with pixels
        let attrs = Window::default_attributes()
            .with_title("Sand Game with N-Body Gravity")
            .with_inner_size(LogicalSize::new(WIDTH + 50, HEIGHT + 50));
        let window = Arc::new(event_loop.create_window(attrs).expect("window creation failed"));
        let surface_texture = SurfaceTexture::new(WIDTH + 50, HEIGHT + 50, window.clone());
        self.pixels = Some(Pixels::new(WIDTH + 50, HEIGHT + 50, surface_texture).expect("pixels init failed"));
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            // Close program gracefully
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            // Fix pixels location when window resizes
            WindowEvent::Resized(size) => {
                self.pixels.as_mut().unwrap().resize_surface(size.width, size.height).unwrap();
            }
            // Render the frame in the window
            WindowEvent::RedrawRequested => {
                let pixels = self.pixels.as_mut().unwrap();
                pixels.frame_mut().copy_from_slice(&self.pixel_data);
                pixels.render().expect("Render failed");
            }
            // Capture mouse position and draw if mouse is held
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse_position = position;
                if self.mouse_held {
                    draw_selected_atom(&self.mouse_position, &mut self.simulation, &mut self.cell_to_vec_index, &mut self.filled_indices, &self.selected_atom, &mut self.spacetime, &mut self.spacetime_indices, &mut self.spacetime_vec_index, &mut self.spacetime_data);
                    detect_ui_click(&self.mouse_position, &mut self.pixel_data);
                }
            }
            WindowEvent::MouseInput { state, .. } => {
                if state == ElementState::Pressed {
                    draw_selected_atom(&self.mouse_position, &mut self.simulation, &mut self.cell_to_vec_index, &mut self.filled_indices, &self.selected_atom, &mut self.spacetime, &mut self.spacetime_indices, &mut self.spacetime_vec_index, &mut self.spacetime_data);
                    detect_ui_click(&self.mouse_position, &mut self.pixel_data);
                    self.mouse_held = true
                } else {
                    self.mouse_held = false
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed {
                    match event.physical_key {
                        winit::keyboard::PhysicalKey::Code(KeyCode::Digit1) => {
                            self.selected_atom = Atom::Sand
                        }
                        winit::keyboard::PhysicalKey::Code(KeyCode::Digit2) => {
                            self.selected_atom = Atom::Water
                        }
                        winit::keyboard::PhysicalKey::Code(KeyCode::Digit0) => {
                            self.debug_view = !self.debug_view;
                        }
                        _ => {}
                    }
                }
            }
            // Other window events go here
            _ => {}
        }
    }

    // Updates the game state then tells winit to redraw as fast as possible
    fn about_to_wait(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop) {
        update_spacetime(&mut self.simulation, &mut self.spacetime, &mut self.spacetime_indices, &mut self.spacetime_vec_index, &mut self.spacetime_data);
        update_state(&mut self.simulation, &mut self.filled_indices, &mut self.cell_to_vec_index, &mut self.filled_indices_fast, &mut self.cell_to_vec_index_fast, &mut self.spacetime_vec_index, &mut self.spacetime_data);

        if !self.debug_view {
            update_pixels(&mut self.simulation, &mut self.pixel_data);
        } else {
            draw_debug_pixels(&mut self.spacetime, &mut self.pixel_data, &mut self.spacetime_vec_index, &mut self.spacetime_data);
        }

        self.window.as_ref().unwrap().request_redraw();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // track the mouse position and click state
    let mouse_position: PhysicalPosition<f64> = PhysicalPosition { x: 0.0, y: 0.0 };

    let mut pixel_data: Vec<u8> = vec![0; ((WIDTH + 50) * (HEIGHT + 50) * 4) as usize];
    
    // populates the pixels vec<u8> with an initial dark background
    // RGBA format: 4 bytes per pixel (Red, Green, Blue, Alpha)
    // Alpha is initialized at game start, but never updated because
    // pixels crate doesn't really use it.
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let index = get_pixel_index(x, y);
            pixel_data[index] = 20;
            pixel_data[index + 1] = 20;
            pixel_data[index + 2] = 20;
            pixel_data[index + 3] = 255;
        }
    }

    for y in 0..(HEIGHT + 50) {
        for x in 0..(WIDTH + 50) {
            let index = get_pixel_index(x, y);
            if y > HEIGHT - 100 || x > WIDTH - 100 {
                pixel_data[index] = 80;
                pixel_data[index + 1] = 80;
                pixel_data[index + 2] = 80;
                pixel_data[index + 3] = 255;
            }
        }
    }

    // creates the logical array to store atoms, filling it with empty and then drawing void around the edges
    let mut simulation: Vec<Atom> = vec![Atom::Empty; ((WIDTH + BORDER * 2) * (HEIGHT + BORDER * 2)) as usize];

    for y in 0..HEIGHT + BORDER * 2 {
        for x in 0..WIDTH + BORDER * 2 {
            let index = (y * (WIDTH + BORDER * 2) + x) as usize;
            if x <= BORDER {
                simulation[index] = Atom::Void;
            } else if x >= WIDTH + BORDER {
                simulation[index] = Atom::Void;
            } else if y <= BORDER {
                simulation[index] = Atom::Void;
            } else if y >= HEIGHT + BORDER {
                simulation[index] = Atom::Void;
            }
        }
    }

    /*
        These two vectors track our filled cells, together they are used to efficiently 
        pick from filled cells for rule resolution and to efficiently remove cells from 
        the rule resolution list when no longer filled.

        Operations:
        - Get random filled cell: grab random entry from filled_indices, look up that index in the sim
        - Check if given cell is full: check cell_to_vec_index using sim index
        - Mark a filled cell empty: check sim index in cell_to_vec_index to get filled_indices index, 
          swap_remove filled_indices index, update cell_to_vec_index, and then update cell_to_vec_index 
          for swapped element (which was the last element in filled_indices)
        - Add a filled cell: push sim index to filled_indices, add the filled_indices index to 
          cell_to_vec_index using the sim index
    */
    let mut filled_indices: Vec<usize> = Vec::new();
    let mut cell_to_vec_index: Vec<Option<usize>> = vec![None; ((WIDTH + BORDER * 2) * (HEIGHT + BORDER * 2)) as usize];

    // These register atoms that I want to move FAST, like flowing liquids. Fast atoms get 
    // extra passes per frame. They use almost identical functions to the regular filled indices.
    let mut filled_indices_fast: Vec<usize> = Vec::new();
    let mut cell_to_vec_index_fast: Vec<Option<usize>> = vec![None; ((WIDTH + BORDER * 2) * (HEIGHT + BORDER * 2)) as usize];

    // create the spacetime layer.  this uses almost identical logic as the matter layer, 
    // but the only atoms that exist on in are void and gravitons
    let mut spacetime: Vec<Atom> = vec![Atom::Empty; ((WIDTH + BORDER * 2) * (HEIGHT + BORDER * 2)) as usize];

    let mut spacetime_indices: Vec<usize> = Vec::new();
    let mut spacetime_vec_index: Vec<Option<usize>> = vec![None; ((WIDTH + BORDER * 2) * (HEIGHT + BORDER * 2)) as usize];

    // gravitons carry data, which is stored here.  This vec is the same size as spacetime_indices
    // the spacetime indices updating code also updates spacetime_data (but since the indexes)
    // are the same, they share the same vec_index above
    let mut spacetime_data: Vec<GravitonData> = Vec::new();

    // create a BORDER for spacetime
    for y in 0..HEIGHT + BORDER * 2 {
        for x in 0..WIDTH + BORDER * 2 {
            let index = (y * (WIDTH + BORDER * 2) + x) as usize;
            if x <= BORDER {
                spacetime[index] = Atom::Void;
            } else if x >= WIDTH + BORDER {
                spacetime[index] = Atom::Void;
            } else if y <= BORDER {
                spacetime[index] = Atom::Void;
            } else if y >= HEIGHT + BORDER {
                spacetime[index] = Atom::Void;
            }
        }
    }

    // For selecting atoms with the keyboard
    let mut selected_atom = Atom::Sand;

    // load font for UI
    let font_data = include_bytes!("Roboto-Regular.ttf");
    let font = Font::from_bytes(font_data.as_ref(), fontdue::FontSettings::default()).unwrap();

    // draw the UI, then hand everything to the handler
    draw_basic_ui(&mut pixel_data, font);

    let mut event_loop = EventLoop::new()?;

    let mut game = Game {
        window: None,
        pixels: None,
        mouse_position,
        mouse_held: false,
        debug_view: false,
        pixel_data,
        simulation,
        filled_indices,
        cell_to_vec_index,
        filled_indices_fast,
        cell_to_vec_index_fast,
        spacetime,
        spacetime_indices,
        spacetime_vec_index,
        spacetime_data,
        selected_atom,
    };

    event_loop.run_app(&mut game)?;

    Ok(())
}

// Updates pixel buffer with simulation view (RGB format)
fn update_pixels(simulation: &mut Vec<Atom>, pixel_data: &mut Vec<u8>) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let sim_index = get_sim_index(x, y);
            let pixel_index = get_pixel_index(x, y);
            match simulation[sim_index] {
                Atom::Empty => {
                    pixel_data[pixel_index] = 20;
                    pixel_data[pixel_index + 1] = 20;
                    pixel_data[pixel_index + 2] = 20;
                },
                Atom::Sand => {
                    pixel_data[pixel_index] = 190;
                    pixel_data[pixel_index + 1] = 160;
                    pixel_data[pixel_index + 2] = 110;
                },
                Atom::Water | Atom::WestWater | Atom::EastWater => {
                    pixel_data[pixel_index] = 70;
                    pixel_data[pixel_index + 1] = 110;
                    pixel_data[pixel_index + 2] = 150;
                },
                _ => {
                    pixel_data[pixel_index] = 20;
                    pixel_data[pixel_index + 1] = 20;
                    pixel_data[pixel_index + 2] = 20;
                }
            }
        }
    }
}

// shows the gravitons in the simulation view
fn draw_debug_pixels(spacetime: &mut Vec<Atom>, pixel_data: &mut Vec<u8>, spacetime_vec_index: &mut Vec<Option<usize>>, spacetime_data:&mut Vec<GravitonData>) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let sim_index = get_sim_index(x, y);
            let pixel_index = get_pixel_index(x, y);

            match spacetime[sim_index] {
                Atom::Graviton => {
                    let vec_index = spacetime_vec_index[sim_index].unwrap();
                    let brightness = spacetime_data[vec_index].magnitude as f32 / 255.0;
                    
                    match spacetime_data[vec_index].direction {
                        Some(0) => {
                            // South - Red
                            pixel_data[pixel_index] = (255.0 * brightness) as u8;
                            pixel_data[pixel_index + 1] = (0.0 * brightness) as u8;
                            pixel_data[pixel_index + 2] = (0.0 * brightness) as u8;
                        }
                        Some(1) => {
                            // Southwest - Orange
                            pixel_data[pixel_index] = (255.0 * brightness) as u8;
                            pixel_data[pixel_index + 1] = (128.0 * brightness) as u8;
                            pixel_data[pixel_index + 2] = (0.0 * brightness) as u8;
                        }
                        Some(2) => {
                            // West - Yellow
                            pixel_data[pixel_index] = (255.0 * brightness) as u8;
                            pixel_data[pixel_index + 1] = (255.0 * brightness) as u8;
                            pixel_data[pixel_index + 2] = (0.0 * brightness) as u8;
                        }
                        Some(3) => {
                            // Northwest - Green
                            pixel_data[pixel_index] = (0.0 * brightness) as u8;
                            pixel_data[pixel_index + 1] = (255.0 * brightness) as u8;
                            pixel_data[pixel_index + 2] = (0.0 * brightness) as u8;
                        }
                        Some(4) => {
                            // North - Cyan
                            pixel_data[pixel_index] = (0.0 * brightness) as u8;
                            pixel_data[pixel_index + 1] = (255.0 * brightness) as u8;
                            pixel_data[pixel_index + 2] = (255.0 * brightness) as u8;
                        }
                        Some(5) => {
                            // Northeast - Blue
                            pixel_data[pixel_index] = (0.0 * brightness) as u8;
                            pixel_data[pixel_index + 1] = (0.0 * brightness) as u8;
                            pixel_data[pixel_index + 2] = (255.0 * brightness) as u8;
                        }
                        Some(6) => {
                            // East - Purple
                            pixel_data[pixel_index] = (128.0 * brightness) as u8;
                            pixel_data[pixel_index + 1] = (0.0 * brightness) as u8;
                            pixel_data[pixel_index + 2] = (255.0 * brightness) as u8;
                        }
                        Some(7) => {
                            // Southeast - Pink
                            pixel_data[pixel_index] = (255.0 * brightness) as u8;
                            pixel_data[pixel_index + 1] = (0.0 * brightness) as u8;
                            pixel_data[pixel_index + 2] = (128.0 * brightness) as u8;
                        }
                        _ => {
                            // No direction - White (based on magnitude)
                            pixel_data[pixel_index] = (255.0 * brightness) as u8;
                            pixel_data[pixel_index + 1] = (255.0 * brightness) as u8;
                            pixel_data[pixel_index + 2] = (255.0 * brightness) as u8;
                        }
                    }
                },
                _ => {
                    pixel_data[pixel_index] = 20;
                    pixel_data[pixel_index + 1] = 20;
                    pixel_data[pixel_index + 2] = 20;
                }
            }
        }
    }
}

// Updates simulation state: processes all filled cells once, and fast cells 3 times per frame
fn update_state(simulation: &mut Vec<Atom>, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>, spacetime_vec_index: &mut Vec<Option<usize>>, spacetime_data:&mut Vec<GravitonData>) {
    for _iteration in 0..filled_indices.len() {
        if let Some(index) = get_random_filled_cell(filled_indices){
            match_simulation(index, simulation, filled_indices, cell_to_vec_index, filled_indices_fast, cell_to_vec_index_fast, spacetime_vec_index, spacetime_data);
        }
    }

    for _iteration in 0..(filled_indices_fast.len() * 3) {
        if let Some(index) = get_random_fast_cell(filled_indices_fast) {
            match_simulation(index, simulation, filled_indices, cell_to_vec_index, filled_indices_fast, cell_to_vec_index_fast, spacetime_vec_index, spacetime_data);
        }
    }
}

// Updates spacetime state: processes all gravitons once
fn update_spacetime(simulation: &mut Vec<Atom>, spacetime: &mut Vec<Atom>, spacetime_indices: &mut Vec<usize>, spacetime_vec_index: &mut Vec<Option<usize>>, spacetime_data:&mut Vec<GravitonData>) {
    for _iteration in 0..spacetime_indices.len() {
        if let Some(index) = get_random_spacetime_cell(spacetime_indices) {
            match_spacetime(index, simulation, spacetime, spacetime_indices, spacetime_vec_index, spacetime_data);
        }
    }
}

fn detect_ui_click(position: &PhysicalPosition<f64>, pixel_data: &mut Vec<u8>) {    
    // get mouse position (rounded to nearest integer for grid coordinates)
    let x = position.x.round();
    let y = position.y.round();

    // check UI region bounds and paint it white if it is for now
    if x < (WIDTH + 50) as f64 && y < (HEIGHT + 50) as f64 {
        if x >= WIDTH as f64 || y >= HEIGHT as f64 {
            let pixel_index = get_pixel_index(x as u32, y as u32);
            pixel_data[pixel_index] = 245;
            pixel_data[pixel_index + 1] = 245;
            pixel_data[pixel_index + 2] = 245;
            pixel_data[pixel_index + 3] = 255;
        }
    }
}

// this function sucks but I give up on figuring this out
fn draw_basic_ui(pixel_data: &mut Vec<u8>, font: Font) {
    let instructions = String::from("press 1 for sand, press 2 for water, press 0 to show gravitons");
    let mut cursor_x = 10;
    let cursor_y = HEIGHT + 10;
    
    for letter in instructions.chars() {
        let (metrics, bitmap) = font.rasterize(letter, 30.0);

        // calculate where the glyph should start
        // there is a problem with how I am aligning this but no matterr how many examples I read online I can not figure it out
        let glyph_start_x = cursor_x as i32 + metrics.xmin;
        let glyph_start_y = cursor_y as i32 + (30.0 - metrics.bounds.height).round() as i32 - metrics.ymin;

        // loop through the pixels in the bmp
        for y in 0..metrics.height {
            for x in 0..metrics.width {
                // need to only draw pixels with information
                let bitmap_index = (x + y * metrics.width) as usize;
                let alpha = bitmap[bitmap_index];
                
                if alpha > 0 {
                    // calculate screen position
                    let screen_x = (glyph_start_x + x as i32) as u32;
                    let screen_y = (glyph_start_y + y as i32) as u32;
                    let pixel_index = get_pixel_index(screen_x, screen_y);
                    
                    // draw white pixel
                    pixel_data[pixel_index] = 255;
                    pixel_data[pixel_index + 1] = 255;
                    pixel_data[pixel_index + 2] = 255;
                    pixel_data[pixel_index + 3] = alpha; // use the pixel alpha to get proper curves
                }
            }
        }
        // advance cursor
        cursor_x += metrics.advance_width as u32;

    }
}