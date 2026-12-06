pub mod config;
pub mod input;
pub mod renderer;
pub mod scheduler;
pub mod task;
pub mod tasks_container;
pub mod types;
pub mod workload_generator;

use crate::input::Input;
use crate::renderer::terminal::TerminalRender;
use crate::scheduler::SchedulerCore;
use crate::scheduler::fcfs::FCFS;
use crate::workload_generator::WorkLoadGenerator;

fn main() {
    let mut renderer = TerminalRender::default();
    let mut generator = WorkLoadGenerator::default();
    let core = SchedulerCore::new(Input::get_dt());
    let mut model = FCFS::new(&core);

    loop {
        model.step();
        generator.add_task_if_due(&mut model.storage, core.dt);
        renderer.render(&model.storage);
    }
}
