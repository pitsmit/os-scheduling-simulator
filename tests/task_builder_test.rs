use os_scheduling_simulator::task::task_builder::TaskBuilder;

#[test]
fn get_new_task() {
    let mut builder = TaskBuilder::default();

    let actual_task = builder.new_task();

    assert_eq!(actual_task.queue_time, 0.0);
    assert_eq!(actual_task.id, 1);
}
