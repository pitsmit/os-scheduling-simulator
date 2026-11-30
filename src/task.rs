use crate::{
    color::{self, COLORS, Color},
    config::Config,
};

pub struct Task<'a> {
    pub queue_time: f64,
    pub rest_of_serving_time: f64,
    pub color: &'a Color<'a>,
}

impl<'a> Task<'a> {
    pub fn new() -> Self {
        let color = &COLORS[color::generate_index()];
        Self {
            queue_time: 0.0,
            rest_of_serving_time: Config::gen_request_time(),
            color,
        }
    }

    pub fn serve(&mut self, dt: f64) {
        self.rest_of_serving_time -= dt;
    }
}
