use os_scheduling_simulator::cpu::Cpu;
use os_scheduling_simulator::modeling_params::ModelingParams;
use os_scheduling_simulator::renderer::render_trait::Render;
use os_scheduling_simulator::renderer::terminal::Terminal;
use os_scheduling_simulator::scheduler::algorithms::fcfs::FCFS;
use os_scheduling_simulator::task::Task;
use os_scheduling_simulator::task_generator::TaskGenerator;
use os_scheduling_simulator::tasks_container::TaskContainer;

fn main() {
    let params = ModelingParams {
        dt: 0.5,
        percent_of_short_task: 80.0,
        arrival_rate: 500.0,
    };
    let algo = Box::new(FCFS::new(&params));
    let mut cpu = Cpu::new(4, algo);
    let mut renderer = Terminal::new();
    let mut generator = TaskGenerator::new(&params);
    let mut tasks: TaskContainer<Task> = TaskContainer::default();

    loop {
        cpu.process(&mut tasks, params.dt);
        tasks.update_queue_times(params.dt);
        cpu.imitate_time();
        renderer.render(&tasks);
        tasks.push_back_option(generator.next());
    }
}
