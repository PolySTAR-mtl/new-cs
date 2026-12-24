#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bmi088ImuError<E> {
    I2c(E),
    InvalidAccelerometerId(u8),
    InvalidGyroscopeId(u8),
    AccelerometerConfiguration,
    AccelerometerFatal,
}

impl<E> From<E> for Bmi088ImuError<E> {
    fn from(e: E) -> Self {
        Bmi088ImuError::I2c(e)
    }
}
