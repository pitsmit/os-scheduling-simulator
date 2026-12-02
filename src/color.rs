pub struct Color {
    pub prefix: &'static str,
    pub postfix: &'static str,
}

const BLACK: Color = Color {
    prefix: "\x1b[30m",
    postfix: "\x1b[0m",
};

const RED: Color = Color {
    prefix: "\x1b[31m",
    postfix: "\x1b[0m",
};

const GREEN: Color = Color {
    prefix: "\x1b[32m",
    postfix: "\x1b[0m",
};

const YELLOW: Color = Color {
    prefix: "\x1b[33m",
    postfix: "\x1b[0m",
};

const BLUE: Color = Color {
    prefix: "\x1b[34m",
    postfix: "\x1b[0m",
};

const MAGENTA: Color = Color {
    prefix: "\x1b[35m",
    postfix: "\x1b[0m",
};

const CYAN: Color = Color {
    prefix: "\x1b[36m",
    postfix: "\x1b[0m",
};

const WHITE: Color = Color {
    prefix: "\x1b[37m",
    postfix: "\x1b[0m",
};

use rand::RngExt;

pub struct ColorBuilder {}

impl ColorBuilder {
    const COLORS_SIZE: usize = 8;
    const COLORS: [Color; Self::COLORS_SIZE] =
        [BLACK, RED, GREEN, YELLOW, BLUE, MAGENTA, CYAN, WHITE];

    pub fn new() -> &'static Color {
        &Self::COLORS[Self::generate_index()]
    }

    fn generate_index() -> usize {
        let mut rng = rand::rng();
        rng.random_range(0..Self::COLORS_SIZE)
    }
}
