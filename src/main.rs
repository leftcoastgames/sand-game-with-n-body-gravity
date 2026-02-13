use pixels::{Pixels, SurfaceTexture};
use winit::dpi::LogicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::window::WindowBuilder;

// TODO: make this configurable
const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
            pixel_data[index] = 0;
            pixel_data[index + 1] = 0;
            pixel_data[index + 2] = 0;
            pixel_data[index + 3] = 255;
        }
    }
    
    // the event loop that actually does stuff
    event_loop.run(move |event, elwt| {
        match event {
            // closes the program gracefully
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => elwt.exit(),

            // adjusts pixels if the window doesn't match them anymore
            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } => {
                pixels.resize_surface(size.width, size.height).unwrap();
            }

            // THIS is the one that renders the frame
            Event::WindowEvent {
                event: WindowEvent::RedrawRequested,
                ..
            } => {
                pixels.frame_mut().copy_from_slice(&pixel_data);
                pixels.render().expect("Render failed");
            }

            // tells window to render as fast as possible
            Event::AboutToWait => {
                window.request_redraw();       
            }

            _ => (),
        }
    })?;
    
    Ok(())
}

// fn draw_white_pixel(clickpos, pixel_data: &mut Vec<u8>) {

// }