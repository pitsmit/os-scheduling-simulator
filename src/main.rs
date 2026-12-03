pub mod color;
pub mod config;
pub mod fcfs;
pub mod input;
pub mod task;
pub mod tasks_container;
pub mod terminal_render;
pub mod types;
pub mod workload_generator;

use crate::fcfs::FCFS;
use crate::input::Input;

fn main() {
    let mut model = FCFS::new(Input::get_dt());
    model.run();
}
