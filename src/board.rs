use crate::play::Play;

pub struct Board {
    pub sets: Vec<Play>,
}

impl Board {
    pub fn new() -> Self {
        Self { sets: Vec::new() }
    }
}
