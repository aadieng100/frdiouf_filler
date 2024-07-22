use std::io::{Lines, StdinLock};

// use crate::types::Player;

// use sdl2::{pixels::Color, rect::{Point, Rect}, render::{Canvas, WindowCanvas}, sys::Window};

use super::types::{Anfield, Player};
pub static WINDOW_WIDTH: u32 = 400;
pub static WINDOW_HEIGHT: u32 = 400;

impl Anfield {
    pub fn new() -> Self {
        Self { 
            row: 0, 
            column: 0,
            shape: Vec::new()
        }
    }

    pub fn update(&mut self, lines: &mut Lines<StdinLock<'static>>) {
        if let Some(result) = lines.next() {
            match result {
                Ok(line) => {
                    let parts = line.replace(":", "").replace("Anfield ", "").split_whitespace().map(|elem| elem.parse().unwrap()).collect::<Vec<usize>>();
                    _ = lines.next();
                    self.shape = [].to_vec();
                    for _ in 0..parts[1] {
                        if let Some(Ok(line)) = lines.next() {
                            let mut row = Vec::new();
                            line.replace("\n", "").chars().for_each(|ch| row.push(ch as u8));
                            self.shape.push(row[4..=row.len() - 1].to_vec());
                        }
                    }
                    self.column = parts[0];
                    self.row = parts[1];
                },
                Err(error) => {} ,
            }
            
        }
    }

    // pub fn draw(&self, canvas: &mut WindowCanvas, player: &Player) {
    //     canvas.set_draw_color(Color::WHITE);
    //     let line_width = WINDOW_WIDTH / self.row as u32;
    //     let line_height = WINDOW_HEIGHT / self.column as u32;
    
    //     let mut intervale_w = 0;
    //     let mut intervale_h = 0;
    
    //     while intervale_w < WINDOW_WIDTH {
    //         canvas
    //             .draw_line(
    //                 Point::new(intervale_w as i32, 0),
    //                 Point::new(intervale_w as i32, WINDOW_HEIGHT as i32),
    //             )
    //             .unwrap();
    //         intervale_w += line_height;
    //     }
    
    //     while intervale_h < WINDOW_HEIGHT {
    //         canvas
    //             .draw_line(
    //                 Point::new(0, intervale_h as i32),
    //                 Point::new(WINDOW_WIDTH as i32, intervale_h as i32),
    //             )
    //             .unwrap();
    //         intervale_h += line_width;
    //     }
    
    //     for x in 0..self.row {
    //         for y in 0..self.column {
    //             if self.shape[x][y] == player.symbol.actual
    //                 || self.shape[x][y] == player.symbol.last
    //             {
    //                 let rect = Rect::new(
    //                     x as i32 * line_width as i32,
    //                     y as i32 * line_height as i32,
    //                     line_width,
    //                     line_height,
    //                 );
    //                 canvas.set_draw_color(Color::BLUE);
    //                 canvas.fill_rect(rect).unwrap();
    //             }
    //             if self.shape[x][y] != player.symbol.actual
    //                 && self.shape[x][y] != player.symbol.last
    //                 && self.shape[x][y] != b'.'
    //             {
    //                 let rect = Rect::new(
    //                     x as i32 * line_width  as i32,
    //                     y as i32 * line_height as i32,
    //                     line_width,
    //                     line_height,
    //                 );
    //                 canvas.set_draw_color(Color::RED);
    //                 canvas.fill_rect(rect).unwrap();
    //             }
    //         }
    //     }
    // }

    // pub fn render(&self, canvas: &mut WindowCanvas, player: &Player){
    //     canvas.clear();
    //    self.draw(canvas, player);
    //     canvas.set_draw_color(Color::RGBA(0, 0, 0, 200));
    //     canvas.present();
       
    // }

}