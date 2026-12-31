pub trait ControlLoop {
    fn get_next_output(&self, measured_value: f32) -> f32;
    fn set_target_value(&mut self, target_output: f32);
    fn reset(&mut self);
}