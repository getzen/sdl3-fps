
use std::io::Write;
use std::time::Instant;

use sdl3::event::Event;
use sdl3::image::LoadTexture;
use sdl3::pixels::Color;
use sdl3::render::{FPoint, FRect};

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let sdl_context = sdl3::init()?;
    let video_subsystem = sdl_context.video()?;

    // "0" is off, "1" is on. Must be set here, before building the window.
    //sdl3::hint::set(sdl3::hint::names::RENDER_VSYNC, "0");
    // See below for a more flexible way to turn vsync on and off.

    let window = video_subsystem
        .window("sdl3-fps", 800, 800) // logical size
        .position_centered()
        .high_pixel_density()
        .resizable()
        .build()?;

    let mut canvas = window.into_canvas();

    // Turn on vsync to provide a consistent frame rate.
    // unsafe {
    //     sdl3_sys::render::SDL_SetRenderVSync(canvas.raw(), 1);
    // }

    // Compensate for high_pixel_density().
    canvas.set_logical_size(
        800,
        800,
        sdl3::sys::render::SDL_RendererLogicalPresentation::LETTERBOX,
    )?;

    // For computation of time delta between frames.
    let mut last_time = Instant::now();
    let mut fps_update_time = 1.0;
    let mut rotation = 0f64;

    let texture_creator = canvas.texture_creator();
    let texture = texture_creator.load_texture("hex.png")?;

    print!("fps: ");

    'mainloop: loop {
        // Calculate and print fps every half second.
        let time_now = Instant::now();
        let time_delta = time_now.duration_since(last_time).as_secs_f64();
        last_time = time_now;
        fps_update_time -= time_delta;
        if fps_update_time < 0.0 {
            fps_update_time = 0.5;
            let fps = (1.0 / time_delta).floor();
            print!("{fps} ");
            std::io::stdout().flush()?;
        }

        rotation += 60.0 * time_delta;

        for event in sdl_context.event_pump()?.poll_iter() {
            match event {
                Event::Quit { .. } => {
                    break 'mainloop;
                }
                _ => {}
            }
        }

        canvas.set_draw_color(Color::RGB(30, 30, 30));
        canvas.clear();

        canvas.set_draw_color(Color::RGB(50, 255, 50));
        canvas.draw_line(FPoint::new(100., 100.), FPoint::new(700., 700.))?;

        let size = FPoint::new(texture.width() as f32, texture.height() as f32);
        let dst = FRect::new(200., 200., size.x, size.y);
        let center = FPoint::new(size.x * 0.5, size.y * 0.5);
        canvas.copy_ex(&texture, None, dst, rotation, center, false, false)?;

        canvas.present();

        // This causes a slight, but noticable, visual jitter with the rotating hex:
        // let sleep_time = 1.0 / 120.0;
        // std::thread::sleep(std::time::Duration::from_secs_f32(sleep_time));

        // So does this:
        unsafe {
            sdl3_sys::timer::SDL_DelayNS(1_000_000_000 / 120);
        }
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run()?;
    Ok(())
}