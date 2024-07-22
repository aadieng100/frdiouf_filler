use std::io;

use game::types::{Anfield, Player};
mod game;

fn main() {
    let stdin = io::stdin();
    let handler = stdin;
    let mut lines = handler.lines();
    let mut player = Player::new();
    let mut anfield = Anfield::new();

    loop {
        player.get_symbol(&mut lines);
        anfield.update(&mut lines);
        player.get_piece(&mut lines);
        player.play(&mut anfield);
    }
}
