use std::cmp::Ordering;

use crate::{tasks_container::TaskContainer, types::Time};

pub struct Kernel;

impl Kernel {
    pub fn process(&mut self, storage: &mut TaskContainer, dt: Time) {
        let mut dt = dt;
        while dt >= 0.0 {
            let Some(current) = storage.tasks.get_mut(0) else {
                return;
            };
            match current.rest_of_serving_time.total_cmp(&dt) {
                Ordering::Less => {
                    let save = current.rest_of_serving_time;
                    current.serve(dt);
                    storage.tasks.pop_front();
                    dt -= save;
                }
                Ordering::Equal => {
                    current.serve(dt);
                    storage.tasks.pop_front();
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
