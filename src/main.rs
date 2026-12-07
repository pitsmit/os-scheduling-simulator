use os_scheduling_simulator::input::Input;
use os_scheduling_simulator::renderer::terminal::TerminalRender;
use os_scheduling_simulator::scheduler::SchedulerCore;
use os_scheduling_simulator::scheduler::fcfs::FCFS;
use os_scheduling_simulator::workload_generator::WorkLoadGenerator;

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
