use nalgebra::Vector3;

use uom::si::{
    acceleration::meter_per_second_squared,
    angular_velocity::degree_per_second,
    f32::{Acceleration, AngularVelocity, ThermodynamicTemperature},
    thermodynamic_temperature::degree_celsius,
};

use embedded_hal_async::{delay::DelayNs, i2c::I2c};

use crate::imu::{
    bmi088::{
        accelerometer::{AccelerometerBandwidth, AccelerometerPowerControl},
        gyroscope::GyroscopePowerMode,
        registers::GYRO_CHIP_ID,
    },
    ImuMeasurements,
    Imu,
};

use super::{
    accelerometer::{AccelerometerOutputDataRate, AccelerometerPowerMode, AccelerometerRange},
    config::Config,
    error::Bmi088ImuError,
    registers::{
        ACC_CHIP_ID, ACC_CONF, ACC_INT_STAT_1, ACC_PWR_CONF, ACC_PWR_CTRL, ACC_RANGE,
        ACC_SOFTRESET, ACC_TEMP_MSB, ACC_X_LSB, GYRO_BANDWIDTH, GYRO_LPM1, GYRO_RANGE,
        GYRO_RATE_X_LSB, GYRO_SOFTRESET,
    },
};

pub struct Bmi088Imu<I2C> {
    i2c: I2C,
    config: Config,
}

impl<I2C> Bmi088Imu<I2C>
where
    I2C: I2c,
{
    pub fn new(i2c: I2C, config: Config) -> Self {
        Self { i2c, config }
    }

    /// Initialize and configure the BMI088.
    pub async fn init<D: DelayNs>(
        &mut self,
        delay: &mut D,
    ) -> Result<(), Bmi088ImuError<I2C::Error>> {
        self.soft_reset(delay).await?;

        // Accelerometer init
        let mut id = [0u8; 1];
        self.read_registers(self.config.accelerometer_address, ACC_CHIP_ID, &mut id)
            .await?;

        const ACC_CHIP_ID_VALUE: u8 = 0x1E;
        if id[0] != ACC_CHIP_ID_VALUE {
            return Err(Bmi088ImuError::InvalidAccelerometerId(id[0]));
        }

        self.write_register(
            self.config.accelerometer_address,
            ACC_PWR_CONF,
            AccelerometerPowerMode::Active.register_value(),
        )
        .await?;
        delay.delay_ms(5).await;
        self.write_register(
            self.config.accelerometer_address,
            ACC_PWR_CTRL,
            AccelerometerPowerControl::On.register_value(),
        )
        .await?;
        delay.delay_ms(50).await;

        self.write_register(
            self.config.accelerometer_address,
            ACC_RANGE,
            self.config.accelerometer_range.register_value(),
        )
        .await?;

        let accelerometer_config = self.config.accelerometer_bandwidth.register_value()
            | self.config.accelerometer_output_data_rate.register_value();
        self.write_register(
            self.config.accelerometer_address,
            ACC_CONF,
            accelerometer_config,
        )
        .await?;

        // Gyroscope init
        self.read_registers(self.config.gyroscope_address, GYRO_CHIP_ID, &mut id)
            .await?;

        const GYRO_CHIP_ID_VALUE: u8 = 0x0F;
        if id[0] != GYRO_CHIP_ID_VALUE {
            return Err(Bmi088ImuError::InvalidGyroscopeId(id[0]));
        }

        self.write_register(
            self.config.gyroscope_address,
            GYRO_RANGE,
            self.config.gyroscope_range.register_value(),
        )
        .await?;

        self.write_register(
            self.config.gyroscope_address,
            GYRO_LPM1,
            GyroscopePowerMode::Normal.register_value(),
        )
        .await?;

        self.write_register(
            self.config.gyroscope_address,
            GYRO_BANDWIDTH,
            self.config.gyroscope_output_data_rate.register_value(),
        )
        .await?;

        Ok(())
    }

    pub async fn soft_reset<D: DelayNs>(
        &mut self,
        delay: &mut D,
    ) -> Result<(), Bmi088ImuError<I2C::Error>> {
        const SOFT_RESET_COMMAND: u8 = 0xB6;

        self.write_register(
            self.config.accelerometer_address,
            ACC_SOFTRESET,
            SOFT_RESET_COMMAND,
        )
        .await?;
        delay.delay_ms(1).await;

        self.write_register(
            self.config.gyroscope_address,
            GYRO_SOFTRESET,
            SOFT_RESET_COMMAND,
        )
        .await?;
        delay.delay_ms(30).await;

        Ok(())
    }

    pub async fn read_acceleration(
        &mut self,
    ) -> Result<Vector3<Acceleration>, Bmi088ImuError<I2C::Error>> {
        let raw = self
            .read_axes(self.config.accelerometer_address, ACC_X_LSB)
            .await?;
        Ok(Vector3::new(
            self.raw_to_acceleration(raw[0]),
            self.raw_to_acceleration(raw[1]),
            self.raw_to_acceleration(raw[2]),
        ))
    }

    pub async fn read_angular_velocity(
        &mut self,
    ) -> Result<Vector3<AngularVelocity>, Bmi088ImuError<I2C::Error>> {
        let raw = self
            .read_axes(self.config.gyroscope_address, GYRO_RATE_X_LSB)
            .await?;
        Ok(Vector3::new(
            self.raw_to_angular_velocity(raw[0]),
            self.raw_to_angular_velocity(raw[1]),
            self.raw_to_angular_velocity(raw[2]),
        ))
    }

    pub async fn read_temperature(
        &mut self,
    ) -> Result<ThermodynamicTemperature, Bmi088ImuError<I2C::Error>> {
        const TEMPERATURE_BYTES: usize = 2;
        let mut buf = [0u8; TEMPERATURE_BYTES];

        self.read_registers(self.config.accelerometer_address, ACC_TEMP_MSB, &mut buf)
            .await?;

        // 11-bit two's complement: MSB holds bits 10..3, LSB holds bits 2..0 in its top 3 bits.
        const RAW_SHIFT: u16 = 5; // Shift right by 5 to get the 11-bit value
        let raw = u16::from_be_bytes([buf[0], buf[1]]) >> RAW_SHIFT;

        const SIGNED_MASK: u16 = 0b1 << 10; // Mask for the sign bit (bit 10)

        let signed = raw as i16 - if raw & SIGNED_MASK != 0 { 2048 } else { 0 };

        let temperature_celsius = signed as f32 * 0.125 + 23.0;

        Ok(ThermodynamicTemperature::new::<degree_celsius>(
            temperature_celsius,
        ))
    }

    pub async fn read_measurements(
        &mut self,
    ) -> Result<ImuMeasurements, Bmi088ImuError<I2C::Error>> {
        Ok(ImuMeasurements {
            acceleration: self.read_acceleration().await?,
            angular_velocity: self.read_angular_velocity().await?,
            temperature: self.read_temperature().await?,
        })
    }

    // --- Conversion Helpers ---

    fn raw_to_acceleration(&self, raw: i16) -> Acceleration {
        const STANDARD_GRAVITY: f32 = 9.80665;
        let g = raw as f32 / self.config.accelerometer_range.sensitivity();

        Acceleration::new::<meter_per_second_squared>(g * STANDARD_GRAVITY)
    }

    fn raw_to_angular_velocity(&self, raw: i16) -> AngularVelocity {
        let dps = raw as f32 / self.config.gyroscope_range.sensitivity();
        AngularVelocity::new::<degree_per_second>(dps)
    }

    // --- Bus Helpers ---

    async fn read_axes(
        &mut self,
        address: u8,
        start: u8,
    ) -> Result<[i16; 3], Bmi088ImuError<I2C::Error>> {
        let mut buf = [0u8; 6];
        self.read_registers(address, start, &mut buf).await?;
        Ok([
            i16::from_le_bytes([buf[0], buf[1]]),
            i16::from_le_bytes([buf[2], buf[3]]),
            i16::from_le_bytes([buf[4], buf[5]]),
        ])
    }

    async fn write_register(
        &mut self,
        address: u8,
        register: u8,
        value: u8,
    ) -> Result<(), Bmi088ImuError<I2C::Error>> {
        self.i2c
            .write(address, &[register, value])
            .await
            .map_err(|e| Bmi088ImuError::I2c(e))?;

        Ok(())
    }

    async fn read_registers(
        &mut self,
        address: u8,
        register: u8,
        buffer: &mut [u8],
    ) -> Result<(), Bmi088ImuError<I2C::Error>> {
        self.i2c
            .write_read(address, &[register], buffer)
            .await
            .map_err(|e| Bmi088ImuError::I2c(e))?;

        Ok(())
    }
}

impl<I2C> Imu for Bmi088Imu<I2C>
where
    I2C: I2c,
{
    type Error = Bmi088ImuError<I2C::Error>;

    async fn init<D: DelayNs>(
        &mut self,
        delay: &mut D,
    ) -> Result<(), Self::Error> {
        self.init(delay).await
    }

    async fn reset<D: DelayNs>(
        &mut self,
        delay: &mut D,
    ) -> Result<(), Self::Error> {
        self.soft_reset(delay).await
    }

    async fn read_measurements(&mut self) -> Result<ImuMeasurements, Self::Error> {
        self.read_measurements().await
    }
}
