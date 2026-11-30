use rand::rng;
use rand_distr::{Distribution, Exp, LogNormal};
pub struct Config;

impl Config {
    pub fn gen_request_time() -> f64 {
        let mut rng = rng();
        let distribution = LogNormal::new(1.5, 0.7).unwrap();
        distribution.sample(&mut rng)
    }

    pub fn gen_arrival_time() -> f64 {
        let mut rng = rng();

        let mean = 2.0;
        let distribution = Exp::new(1.0 / mean).unwrap();

        distribution.sample(&mut rng)
    }

    pub fn get_dt() -> f64 {
        1.0
    }
}
