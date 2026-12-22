use super::{
    accelerometer::{
        AccelerometerOutputDataRate,
        AccelerometerRange,
        AccelerometerBandwidth,
    },
    gyroscope::{
        GyroscopeOutputDataRate,
        GyroscopeRange,
    },
};

pub struct Config {
    pub accelerometer_address: u8,
    pub gyroscope_address: u8,
    pub accelerometer_range: AccelerometerRange,
    pub accelerometer_bandwidth: AccelerometerBandwidth,
    pub accelerometer_output_data_rate: AccelerometerOutputDataRate,
    pub gyroscope_range: GyroscopeRange,
    pub gyroscope_output_data_rate: GyroscopeOutputDataRate,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            accelerometer_address: 0x19,
            gyroscope_address: 0x69,
            accelerometer_range: AccelerometerRange::G3,
            accelerometer_bandwidth: AccelerometerBandwidth::Normal,
            accelerometer_output_data_rate: AccelerometerOutputDataRate::Hz100,
            gyroscope_range: GyroscopeRange::Dps500,
            gyroscope_output_data_rate: GyroscopeOutputDataRate::Hz100,
        }
    }
}