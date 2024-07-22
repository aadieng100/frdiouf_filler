use std::io;
// extern crate sdl2;

use game::{anfield::{WINDOW_HEIGHT, WINDOW_WIDTH}, types::{Anfield, Player}};
// use sdl2::{event::Event, keyboard::Keycode, pixels::Color, rect::Rect};
mod game;

fn main() {
    let stdin = io::stdin();
    let handler = stdin;
    let mut lines = handler.lines();
    let mut player = Player::new();
    let mut anfield = Anfield::new();

    // let sdl_context = sdl2::init().unwrap();
    // let video_subsystem = sdl_context.video().unwrap();

    // let window = video_subsystem
    //     .window("Filler", WINDOW_WIDTH, WINDOW_HEIGHT)
    //     .position_centered()
    //     .build()
    //     .unwrap();

    // let mut canvas = window.into_canvas().build().unwrap();
    // let mut event_pump = sdl_context.event_pump().unwrap();
    // canvas.set_draw_color(Color::RGB(0, 0, 0));

    'running: loop {
        // canvas.clear();
        
        // Process player input and update anfield
        player.get_symbol(&mut lines);
        anfield.update(&mut lines);
        player.get_piece(&mut lines);
        player.play(&mut anfield);

        // // Render the updated state
        // anfield.render(&mut canvas, &player);
        
        // // Present the updated canvas
        // canvas.present();

        // for event in event_pump.poll_iter() {
        //     match event {
        //         Event::Quit { .. }
        //         | Event::KeyDown {
        //             keycode: Some(Keycode::Escape),
        //             ..
        //         } => break 'running,
        //         _ => {}
        //     }
        // }

        // Add a small delay to limit the loop iteration speed
        // std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
