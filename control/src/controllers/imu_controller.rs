use embedded_hal_async::delay::DelayNs;

use polystar_drivers::imu::Imu;

pub struct ImuController<I: Imu> {
    imu: I,
}

impl<I: Imu> ImuController<I> {
    pub fn new(imu: I) -> Self {
        Self { imu }
    }

    pub async fn init<D: DelayNs>(
        &mut self,
        delay: &mut D,
    ) -> Result<(), I::Error> {
        self.imu.init(delay).await
    }

    pub async fn reset<D: DelayNs>(
        &mut self,
        delay: &mut D,
    ) -> Result<(), I::Error> {
        self.imu.reset(delay).await
    }

    pub async fn read_measurements(&mut self) -> Result<polystar_drivers::imu::ImuMeasurements, I::Error> {
        self.imu.read_measurements().await
    }
}