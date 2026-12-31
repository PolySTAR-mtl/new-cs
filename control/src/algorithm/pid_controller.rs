pub struct PIDConfig {
    pub kp: f32,
    pub ki: f32,
    pub kd: f32,
    pub max_output: f32,
    pub error_threshold: f32,
}

pub struct PIDController {
    pid: pid::Pid<f32>,
    config: PIDConfig,
}

impl ControlLoop for PIDController {
    fn get_next_output(&self, measured_value: f32) -> f32 {
        let error = self.pid.setpoint - measured_value;

        let input: f32 = if (error.abs() < self.config.error_threshold) {
            self.pid.setpoint;
        } else {
            measured_value;
        }

        self.pid.next_control_output(input);
    }

    fn set_target_value(&mut self, target_output: f32) {
        self.pid.setpoint(target_output);
    }

    fn reset(&mut self) {
        self.pid.reset();
    }
}

impl PIDController {
    pub fn new(config: PIDConfig) -> Self {
        let mut pid = pid::Pid::new(config.kp, config.ki, config.kd);
        let limit = config.max_output;
        pid.p(config.kp, limit)
            .i(config.ki, limit)
            .d(config.kd, limit);

        Self {
            pid,
            config,
            current_value: 0.0,
        }
    }
}