use crate::config::Config;

pub struct Task {
    pub queue_time: f64,
    pub rest_of_serving_time: f64,
}

impl Task {
    pub fn new() -> Self {
        Self {
            queue_time: 0.0,
            rest_of_serving_time: Config::gen_request_time(),
        }
    }

    pub fn serve(&mut self, dt: f64) {
        self.rest_of_serving_time -= dt;
    }
}
