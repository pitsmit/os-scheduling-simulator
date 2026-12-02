pub mod color;
pub mod config;
pub mod fcfs;
pub mod kernel;
pub mod task;
pub mod tasks_container;
pub mod terminal_render;
pub mod types;
pub mod workload_generator;

use crate::config::Config;
use crate::fcfs::FCFS;

fn main() {
    let mut model = FCFS::new(Config::get_dt());
    model.run();
}
