use std::io::{Lines, StdinLock};

use super::types::Anfield;

impl Anfield {
    pub fn new() -> Self {
        Self {
            row: 0,
            column: 0,
            shape: Vec::new(),
        }
    }

    pub fn update(&mut self, lines: &mut Lines<StdinLock<'static>>) {
        if let Some(result) = lines.next() {
            match result {
                Ok(line) => {
                    let parts = line
                        .replace(":", "")
                        .replace("Anfield ", "")
                        .split_whitespace()
                        .map(|elem| elem.parse().unwrap())
                        .collect::<Vec<usize>>();
                    _ = lines.next();
                    self.shape = [].to_vec();
                    for _ in 0..parts[1] {
                        if let Some(Ok(line)) = lines.next() {
                            let mut row = Vec::new();
                            line.replace("\n", "")
                                .chars()
                                .for_each(|ch| row.push(ch as u8));
                            self.shape.push(row[4..=row.len() - 1].to_vec());
                        }
                    }
                    self.column = parts[0];
                    self.row = parts[1];
                }
                Err(_) => {}
            }
        }
    }
}
