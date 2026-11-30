pub struct Color<'a> {
    pub prefix: &'a str,
    pub postfix: &'a str,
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

pub struct ColorStorage {
    colors: Vec<Color<'static>>,
}

impl ColorStorage {
    pub fn new() -> Self {
        Self {
            colors: vec![BLACK, RED, GREEN, YELLOW, BLUE, MAGENTA, CYAN, WHITE],
        }
    }

    pub fn get_color(&self, id: usize) -> &Color<'static> {
        if let Some(color) = self.colors.get(id) {
            return color;
        }
        self.colors.get(0).unwrap()
    }
}
