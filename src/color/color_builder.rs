use rand::RngExt;

use super::*;

static COLORS: [Color; 8] = [BLACK, RED, GREEN, YELLOW, BLUE, MAGENTA, CYAN, WHITE];

pub struct ColorBuilder;

impl ColorBuilder {
    pub fn random() -> &'static Color {
        &COLORS[Self::generate_index()]
    }

    fn generate_index() -> usize {
        let mut rng = rand::rng();
        rng.random_range(0..COLORS.len())
    }
}
