#[derive(Debug)]
pub struct Player {
    pub name: String,
    pub symbol: Symbol,
    pub piece: Piece,
    pub score: u32,
}


#[derive(Debug)]
pub struct Symbol {
    pub actual: u8,
    pub last: u8,
}



#[derive(Debug,Clone)]
pub struct Anfield {
    pub row: usize,
    pub column: usize,
    pub shape: Vec<Vec<u8>>
}

#[derive(Debug, Clone)]
pub struct Piece {
    pub row: usize,
    pub column: usize,
    pub shape: Vec<Vec<u8>>
}

