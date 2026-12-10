use crate::{algho_trait::Work, task::Task, tasks_container::TaskContainer, types::Time};

pub struct FCFS;

impl Work for FCFS {
    fn process(tasks: &mut TaskContainer<Task>, mut dt: Time) {
        while let Some(current) = tasks.front_mut()
            && dt > 0.0
        {
            if current.rest_of_serving_time > dt {
                current.rest_of_serving_time -= dt;
                break;
            }
            dt -= tasks.pop_front().unwrap().rest_of_serving_time;
        }
    }
}
