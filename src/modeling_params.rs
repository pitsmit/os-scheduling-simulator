use crate::types::Time;

#[derive(Copy, Clone)]
pub struct ModelingParams {
    pub dt: Time,
    pub percent_of_short_task: f64,
    pub arrival_rate: f64, // интенсивность генерации тасок
}
