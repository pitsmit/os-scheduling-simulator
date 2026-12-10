pub mod color_builder;

#[derive(PartialEq)]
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
