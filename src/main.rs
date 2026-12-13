use os_scheduling_simulator::algho_trait::Work;
use os_scheduling_simulator::cpu_config::CPUConfig;
use os_scheduling_simulator::fcfs::FCFS;
use os_scheduling_simulator::modeling_params::ModelingParams;
use os_scheduling_simulator::renderer::render_trait::Render;
use os_scheduling_simulator::renderer::terminal::Terminal;
use os_scheduling_simulator::task::Task;
use os_scheduling_simulator::task_generator::TaskGenerator;
use os_scheduling_simulator::tasks_container::TaskContainer;

fn main() {
    let cpu_config = CPUConfig { n_cpus: 8 };
    let params = ModelingParams {
        dt: 0.5,
        percent_of_short_task: 80.0,
        arrival_rate: 0.5,
        cpu: &cpu_config,
    };
    let mut renderer = Terminal::new(&cpu_config);
    let mut generator = TaskGenerator::new(&params);
    let mut tasks: TaskContainer<Task> = TaskContainer::default();
    let mut algo = FCFS::new(&params);

    loop {
        algo.process(&mut tasks);
        tasks.update_queue_times(params.dt);
        algo.imitate_time();
        renderer.render(&tasks);
        tasks.push_back_option(generator.next());
    }
}
