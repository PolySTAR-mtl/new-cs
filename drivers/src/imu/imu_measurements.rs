use nalgebra::Vector3;
use uom::si::f32::{Acceleration, AngularVelocity, ThermodynamicTemperature};

#[derive(Clone, Copy, Debug)]
pub struct ImuMeasurements {
    pub acceleration: Vector3<Acceleration>,
    pub angular_velocity: Vector3<AngularVelocity>,
    pub temperature: ThermodynamicTemperature,
}
