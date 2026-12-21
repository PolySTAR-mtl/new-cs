use nalgebra::Vector3;

use super::{
    ImuError,
};

pub trait Imu {
    fn read_acceleration(&self) -> Result<Vector3<f32>, ImuError>;
}