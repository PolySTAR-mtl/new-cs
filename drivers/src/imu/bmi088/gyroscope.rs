#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GyroscopeRange {
    /// ±2000 °/s
    Dps2000,
    /// ±1000 °/s
    Dps1000,
    /// ±500 °/s
    Dps500,
    /// ±250 °/s
    Dps250,
    /// ±125 °/s
    Dps125,
}



impl GyroscopeRange {
    pub fn register_value(self) -> u8 {
        match self {
            GyroscopeRange::Dps2000 => 0x0,
            GyroscopeRange::Dps1000 => 0x1,
            GyroscopeRange::Dps500 => 0x2,
            GyroscopeRange::Dps250 => 0x3,
            GyroscopeRange::Dps125 => 0x4,
        }
    }

    /// LSB / (°/s) (sensitivity divisor)
    pub fn sensitivity(self) -> f32 {
        match self {
            GyroscopeRange::Dps2000 => 16.384,
            GyroscopeRange::Dps1000 => 32.768,
            GyroscopeRange::Dps500 => 65.536,
            GyroscopeRange::Dps250 => 131.072,
            GyroscopeRange::Dps125 => 262.144,
        }
    }
}

/// Gyroscope output data rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GyroscopeOutputDataRate {
    Hz2000,
    Hz1000,
    Hz400,
    Hz200,
    Hz100,
}

impl GyroscopeOutputDataRate {
    pub fn register_value(self) -> u8 {
        match self {
            GyroscopeOutputDataRate::Hz2000 => 0x0,
            GyroscopeOutputDataRate::Hz1000 => 0x2,
            GyroscopeOutputDataRate::Hz400 => 0x3,
            GyroscopeOutputDataRate::Hz200 => 0x4,
            GyroscopeOutputDataRate::Hz100 => 0x5,
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GyroscopePowerMode {
    Normal,
    Suspend,
    DeepSuspend,
}

impl GyroscopePowerMode {
    pub fn register_value(self) -> u8 {
        match self {
            GyroscopePowerMode::Normal => 0x00,
            GyroscopePowerMode::Suspend => 0x80,
            GyroscopePowerMode::DeepSuspend => 0x20,
        }
    }
}