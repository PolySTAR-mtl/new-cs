use embedded_hal_async::delay::DelayNs;

use super::ImuMeasurements;

#[allow(async_fn_in_trait)]
pub trait Imu {
    type Error;

    async fn init<D: DelayNs>(
        &mut self,
        delay: &mut D,
    ) -> Result<(), Self::Error>;

    async fn reset<D: DelayNs>(
        &mut self,
        delay: &mut D,
    ) -> Result<(), Self::Error>;

    async fn read_measurements(&mut self) -> Result<ImuMeasurements, Self::Error>;
}