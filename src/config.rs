use crate::types::Time;

pub struct Config;

impl Config {
    pub fn get_dt() -> Time {
        0.001
    }
}
