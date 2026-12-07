use os_scheduling_simulator::task::task_builder::TaskBuilder;

#[test]
fn get_first_id() {
    let mut builder = TaskBuilder::default();
    let expected_id = 1;

    let actual_id = builder.next();

    assert_eq!(expected_id, actual_id);
}

#[test]
fn get_new_task() {
    let mut builder = TaskBuilder::default();

    let actual_task = builder.new_task();

    assert_eq!(actual_task.queue_time, 0.0);
    assert_eq!(actual_task.id, 1);
}
