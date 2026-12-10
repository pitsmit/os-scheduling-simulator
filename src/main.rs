use os_scheduling_simulator::algho_trait::Work;
use os_scheduling_simulator::fcfs::FCFS;
use os_scheduling_simulator::input::Input;
use os_scheduling_simulator::renderer::render_trait::Render;
use os_scheduling_simulator::renderer::terminal::Terminal;
use os_scheduling_simulator::scheduler::SchedulerCore;
use os_scheduling_simulator::task::Task;
use os_scheduling_simulator::tasks_container::TaskContainer;
use os_scheduling_simulator::workload_generator::WorkLoadGenerator;

fn main() {
    let core = SchedulerCore {
        dt: Input::get_dt(),
    };
    let mut renderer = Terminal::default();
    let mut generator = WorkLoadGenerator::new(core.dt);
    let model: FCFS = FCFS { dt: core.dt };
    let mut tasks: TaskContainer<Task> = TaskContainer::default();

    loop {
        model.process(&mut tasks);
        tasks.update_queue_times(core.dt);
        core.imitate_time();
        tasks.push_back_option(generator.next());
        renderer.render(&tasks);
    }
}
