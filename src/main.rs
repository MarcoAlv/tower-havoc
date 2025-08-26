extern crate sdl2;

use sdl2::event::Event;
use sdl2::image::{InitFlag, LoadTexture};
use sdl2::keyboard::Keycode;
use sdl2::rect::Rect;
use std::process;

#[cfg(target_os = "emscripten")]
pub mod emscripten;

pub mod poc;

use poc::call_on_collision;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = sdl2::init().unwrap();
    let video_ctx = ctx.video().unwrap();

    let height: i32 = 480;
    let width: i32 = 640;

    let window = match video_ctx
        .window("rust_to_js", width.try_into()?, height.try_into()?)
        .position_centered()
        .opengl()
        .build()
    {
        Ok(window) => window,
        Err(err) => panic!("failed to create window: {}", err),
    };

    let mut renderer = match window.into_canvas().build() {
        Ok(renderer) => renderer,
        Err(err) => panic!("failed to create renderer: {}", err),
    };

    let _image_context = sdl2::image::init(InitFlag::PNG)?;
    let texture_creator = renderer.texture_creator();

    let path = format!(
        "{}/assets/images/simpletank.png",
        env!("CARGO_MANIFEST_DIR")
    );
    let texture = texture_creator.load_texture(path)?;
    let mut rect = Rect::new(10, 10, 50, 50);

    let green = sdl2::pixels::Color::RGB(30, 150, 20);

    let mut events = ctx.event_pump().unwrap();

    let mut main_loop = || {
        for event in events.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    process::exit(0); 
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    rect.x -= 10;
                    if rect.x < 0 {
                        call_on_collision();
                        rect.x = 0;
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => { 
                    rect.x += 10;
                    if rect.x > width - rect.w {
                        call_on_collision();
                        rect.x = width - rect.w;
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    ..
                } => {
                    rect.y -= 10;
                    if rect.y < 0 {
                        call_on_collision();
                        rect.y = 0;
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => {
                    rect.y += 10;
                    if rect.y > height - rect.h {
                        call_on_collision();
                        rect.y = height - rect.h;
                    }
                }
                _ => {}
            }
        }

        renderer.set_draw_color(green);
        renderer.clear();
        if let Err(e) = renderer.copy(&texture, None, Some(rect)) {
            eprint!("SDL2 error: {}", e);
        };
        renderer.present();
    };

    #[cfg(target_os = "emscripten")]
    use emscripten::emscripten;

    #[cfg(target_os = "emscripten")]
    emscripten::set_main_loop_callback(main_loop);

    #[cfg(not(target_os = "emscripten"))]
    loop {
        main_loop();
    }
}
