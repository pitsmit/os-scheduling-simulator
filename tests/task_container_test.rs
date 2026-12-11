use os_scheduling_simulator::{task::Task, tasks_container::TaskContainer};

#[test]
fn sum_serve_time() {
    let mut storage = TaskContainer::default();
    let mut t1 = Task::default();
    let mut t2 = Task::default();
    let mut t3 = Task::default();
    t1.rest_of_serve = 10.0;
    t2.rest_of_serve = 20.0;
    t3.rest_of_serve = 30.0;
    storage.push_back(t1);
    storage.push_back(t2);
    storage.push_back(t3);
    let expected_time = t1.rest_of_serve + t2.rest_of_serve + t3.rest_of_serve;

    let actual_time = storage.summarised_serve_time();

    assert_eq!(expected_time, actual_time);
}

#[test]
fn sum_serve_time_empty() {
    let storage: TaskContainer<Task> = TaskContainer::default();
    let expected_time = 0.0;

    let actual_time = storage.summarised_serve_time();

    assert_eq!(expected_time, actual_time);
}
