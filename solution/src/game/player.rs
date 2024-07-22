use std::io::{Lines,StdinLock};


use super::types::{Player, Anfield, Symbol, Piece};

impl Player {
    pub fn new() -> Self {
        let symbol = Symbol::new(' ');
        let piece = Piece { row: 0, column: 0, shape: Vec::new()};

        Self {
            name: String::new(),
            symbol,
            piece,
            score: 0
        }
    }

    pub fn opponent(&self) -> Self {
        let symbol = match self.symbol.actual {
            b'@' => Symbol::new('$'),
            _ => Symbol::new('@'),
        };
        Self {
            name: String::new(),
            symbol,
            piece: Piece::new(self.piece.row, self.piece.column, &self.piece.shape),
            score: 0
        }
    }

    pub fn get_symbol(&mut self, lines: &mut Lines<StdinLock<'static>>) {
        if self.name.is_empty() {
            if let Some(opt) = lines.next() {
                match opt {
                    Ok(line) => {
                        self.name = if line.contains("p1") {"p1".to_string()} else {"p2".to_string()};
                        self.symbol = Symbol::new(if line.contains("p1") {'@'} else {'$'});

                    },
                    Err(error) => {}
                }
            }
        }
    }

    pub fn get_piece(&mut self, lines: &mut Lines<StdinLock<'static>>) {
        if let Some(opt) = lines.next() {
            match opt {
                Ok(line) => {
                    let parts = line.replace(":", "").replace("Piece ", "").split_whitespace().map(|elem| elem.parse().unwrap()).collect::<Vec<usize>>();
                    self.piece.shape = [].to_vec();
                    for _ in 0..parts[1] {
                        if let Some(Ok(line)) = lines.next() {
                            let mut vec = Vec::new();
                            line.replace("\n", "").chars().for_each(|ch| vec.push(ch as u8));
                            self.piece.shape.push(vec);
                        }
                    }
                    
                    self.piece.row = parts[1];
                    self.piece.column = parts[0];
                },
                Err(_) => {},
            }
        }
    }

    pub fn can_place_piece(&self, anfield: &Anfield, x: usize, y: usize) -> bool {
        let mut overlap = 0;
        for r in 0..self.piece.row {
            for c in 0..self.piece.column {
                let i = x + r;
                let j = y + c;
                if i >= anfield.row || j >= anfield.column {
                    return false
                }
                let anfield_value = anfield.shape[i][j];
                let piece_value = self.piece.shape[r][c];
                if piece_value != b'.' {
                    if anfield_value == self.symbol.actual || anfield_value == self.symbol.last {
                        overlap += 1;
                    } else if anfield_value != b'.' {
                        return false;
                    }
                }
            }
        }
        overlap == 1
    }

    // pub fn locate_ennemy(&self, anfield: &Anfield) -> Vec<(usize, usize)> {
    //     let mut positions = Vec::new();
    //     for x in 0..anfield.row {
    //         for y in 0..anfield.column {
    //             let cell = anfield.shape[x][y];
    //             if cell != b'.' && cell != self.symbol.actual && cell != self.symbol.last {
    //                 positions.push((x, y));
    //             }
    //         }
    //     }
    //     positions
    // }

    pub fn locate_ennemy(&self, anfield: &Anfield) -> Vec<(usize, usize)> {
        let symbol = &self.symbol;
        anfield.shape.iter().enumerate()
            .flat_map(|(x, row)| row.iter().enumerate()
                .filter(move |&(y, &cell)| cell != b'.' && cell != symbol.actual && cell != symbol.last)
                .map(move |(y, _)| (x, y)))
            .collect()
    }
    

    fn is_preferred(&self, coord: (u32, u32), anfield: &Anfield) -> bool {
        let (x, y) = coord;
        if x > 0 && (anfield.shape[(x - 1) as usize][y as usize] == self.symbol.actual || anfield.shape[(x - 1) as usize][y as usize] == self.symbol.last) {
            return false;
        }
        if y > 0 && (anfield.shape[x as usize][(y - 1) as usize] == self.symbol.actual || anfield.shape[x as usize][(y - 1) as usize] == self.symbol.last) {
            return false;
        }
        if x < (anfield.row as u32) - 1 && (anfield.shape[(x + 1) as usize][y as usize] == self.symbol.actual || anfield.shape[(x + 1) as usize][y as usize] == self.symbol.last) {
            return false;
        }
        if y < (anfield.column as u32) - 1 && (anfield.shape[x as usize][(y + 1) as usize] == self.symbol.actual || anfield.shape[x as usize][(y + 1) as usize] == self.symbol.last) {
            return false;
        }
        true
    }

    // pub fn get_possible_moves(&self, anfield: &Anfield) -> Vec<(u32, u32)>{
    //     let mut possible_moves = Vec::new();

    //     for x in 0..anfield.row {
    //         for y in 0..anfield.column {
    //             if self.can_place_piece(anfield, x, y) {
    //                 possible_moves.push((x as u32, y as u32));
    //             }
    //         }
    //     }
    //     possible_moves
    // }

    pub fn get_possible_moves(&self, anfield: &Anfield) -> Vec<(u32, u32)> {
        let mut mvs: Vec<(u32, u32)> = (0..anfield.row)
            .flat_map(|x| {
                (0..anfield.column)
                    .filter_map(move |y| {
                        if self.can_place_piece(anfield, x, y) {
                            Some((x as u32, y as u32))
                        } else {
                            None
                        }
                    })
            })
            .collect();
    
        if self.symbol.actual == b'$' {
            mvs.reverse();
        }
        mvs
    }
    
    


    // pub fn place_piece(&self, anfield: &mut Anfield, x: usize, y: usize) {
    //     for r in 0..self.piece.row {
    //         for c in 0..self.piece.column {
    //             if self.piece.shape[r][c] != '.' as u8 {
    //                 anfield.shape[x + r][y + c] = self.symbol.actual;
    //             }
    //         }
    //     }
    // }
    pub fn place_piece(&self, anfield: &mut Anfield, x: usize, y: usize) {
        self.piece.shape.iter().enumerate().for_each(|(r, row)| {
            row.iter().enumerate().for_each(|(c, &cell)| {
                if cell != b'.' {
                    anfield.shape[x + r][y + c] = self.symbol.actual;
                }
            });
        });
    }
    

    fn get_closest_move(&self, possible_moves: &Vec<(u32, u32)>, enemy_positions: &[(usize, usize)], anfield: &Anfield) -> (u32, u32) {
        let mut best_move = possible_moves[0];

        for &coord in possible_moves.iter() {
            if self.is_preferred(coord, anfield) {
                let min_distance = min_distance_to_enemy(enemy_positions, coord);

                let current_min_distance = min_distance_to_enemy(enemy_positions, best_move);

                if min_distance < current_min_distance {
                    best_move = coord;
                }
            }
        }
        best_move
    }




    pub fn next_move(&self, anfield: &mut Anfield) -> (u32, u32) {
        let mut best_value = i32::MIN;
        let possible_moves = self.get_possible_moves(anfield);
        if possible_moves.len() == 0 {
           return (0, 0);
        }
        let mut best_move = self.get_closest_move(&possible_moves, &self.locate_ennemy(anfield), anfield);
        for (x, y) in &possible_moves {
            let mut new_anfield = anfield.clone();
            self.place_piece(&mut new_anfield, *x as usize, *y as usize);
            let move_value = alpha_beta(&mut new_anfield, 1, i32::MIN, i32::MAX, false, self, &self.opponent());
            if move_value >= best_value {
                best_value = move_value;
                best_move = (*y as u32, *x as u32);
            }
        }
        best_move
    }


    pub fn play(&self, anfield: &mut Anfield){
        let coord= self.next_move(anfield);
        println!("{} {}",coord.0,coord.1);
    }



}

fn min_distance_to_enemy(enemy_positions: &[(usize, usize)], target: (u32, u32)) -> f32 {
    enemy_positions.iter()
        .map(|&enemy_pos| distance(target, (enemy_pos.0 as u32, enemy_pos.1 as u32)))
        .min_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap()
}

pub fn distance(current: (u32, u32), enemy: (u32, u32)) -> f32 {
    let dx = (enemy.0 - current.0) as f32;
    let dy = (enemy.1 - current.1) as f32;
    (dx * dx + dy * dy).sqrt()
}

impl Symbol {
    pub fn new(piece: char) -> Self {
        if piece == ' ' {
            return Self {
                actual: ' ' as u8,
                last: ' ' as u8,
            };
        }
        let (actual, last) = match piece {
            '@' => ('@' as u8, 'a' as u8),
            _ => ('$' as u8, 's' as u8)
        };

        Self { actual, last}
    }
}


fn evaluate(anfield: &Anfield, player: &Player, opponent: &Player) -> i32 {
    let mut player_score = 0;
    let mut opponent_score = 0;
    for row in &anfield.shape {
        for &cell in row {
            if cell == player.symbol.actual || cell == player.symbol.last {
                player_score += 1;
            } else if cell == opponent.symbol.actual || cell == opponent.symbol.last {
                opponent_score += 1;
            }
        }
    }
    player_score - opponent_score
}


fn alpha_beta(
    anfield: &mut Anfield,
    depth: i32,
    mut alpha: i32,
    mut beta: i32,
    maximizing_player: bool,
    player: &Player,
    opponent: &Player,
) -> i32 {
    if depth == 0 {
        return evaluate(anfield, player, opponent);
    }

    if maximizing_player {
        let mut max_eval = i32::MIN;
        let possible_moves = player.get_possible_moves(anfield);
        for (x, y) in possible_moves {
            player.place_piece(anfield, x as usize, y as usize);
            max_eval = max_eval.max(alpha_beta(anfield, depth - 1, alpha, beta, false, player, opponent));
            alpha = alpha.max(max_eval);
            if max_eval >= beta {
                break;
            }
        }
        max_eval
    } else {
        let mut min_eval = i32::MAX;
        let possible_moves = opponent.get_possible_moves(anfield);
        for (x, y) in possible_moves {
            opponent.place_piece(anfield, x as usize, y as usize);
            min_eval = min_eval.min(alpha_beta(anfield, depth - 1, alpha, beta, true, player, opponent));
            beta = beta.min(min_eval);
            if min_eval <= alpha {
                break;
            }
        }
        min_eval
    }
}


impl Piece {
    pub fn new(row: usize, column: usize, shape: &Vec<Vec<u8>>) -> Self { // might need to read the line here
        Self {
            row,
            column,
            shape: shape.to_vec()
        }
    }
}


