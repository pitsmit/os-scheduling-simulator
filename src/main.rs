use os_scheduling_simulator::input::Input;
use os_scheduling_simulator::renderer::terminal::TerminalRender;
use os_scheduling_simulator::scheduler::SchedulerCore;
use os_scheduling_simulator::scheduler::fcfs::FCFS;
use os_scheduling_simulator::workload_generator::WorkLoadGenerator;

fn main() {
    let core = SchedulerCore::new(Input::get_dt());
    let mut renderer = TerminalRender::default();
    let mut generator = WorkLoadGenerator::new(core.dt);
    let mut model = FCFS::new(&core);

    loop {
        model.step();
        model.storage.push_back_option(generator.next());
        renderer.render(&model.storage);
    }
}
