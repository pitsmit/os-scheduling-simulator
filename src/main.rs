pub mod config;
pub mod input;
pub mod renderer;
pub mod scheduler;
pub mod task;
pub mod tasks_container;
pub mod types;
pub mod workload_generator;

use crate::input::Input;
use crate::scheduler::fcfs::FCFS;

fn main() {
    let mut model = FCFS::new(Input::get_dt());
    model.run();
}
