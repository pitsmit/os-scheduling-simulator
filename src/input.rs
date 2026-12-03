use crate::{config::Config, types::Time};

pub struct Input;

impl Input {
    pub fn get_dt() -> Time {
        Config::get_dt()
    }
}
