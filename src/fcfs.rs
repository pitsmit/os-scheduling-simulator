use std::cmp::Ordering;

use os_scheduling_simulator::{task::Task, tasks_container::TaskContainer, types::Time};

use crate::algho_trait::Work;

pub struct FCFS;

impl Work for FCFS {
    fn process(&mut self, tasks: &mut TaskContainer<Task>, mut dt: Time) {
        while dt >= 0.0 {
            let Some(current) = tasks.front_mut() else {
                return;
            };
            match current.rest_of_serving_time.total_cmp(&dt) {
                Ordering::Less => {
                    let save = current.rest_of_serving_time;
                    current.serve(dt);
                    tasks.pop_front();
                    dt -= save;
                }
                Ordering::Equal => {
                    current.serve(dt);
                    tasks.pop_front();
                    break;
                }
                Ordering::Greater => {
                    current.serve(dt);
                    break;
                }
            }
        }
    }
}
