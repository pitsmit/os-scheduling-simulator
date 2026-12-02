#[derive(Copy, Clone)]
pub struct Task {
    pub queue_time: f64,
    pub rest_of_serving_time: f64,
    pub id: usize,
}

impl Task {
    pub fn serve(&mut self, dt: f64) {
        self.rest_of_serving_time -= dt;
    }
}
