#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccelerometerRange {
    /// ±3 g
    G3,
    /// ±6 g
    G6,
    /// ±12 g
    G12, 
    /// ±24 g
    G24, 
}

impl AccelerometerRange {
    pub fn register_value(self) -> u8 {
        match self {
            AccelerometerRange::G3 => 0x0,
            AccelerometerRange::G6 => 0x1,
            AccelerometerRange::G12 => 0x2,
            AccelerometerRange::G24 => 0x3,
        }
    }

    /// LSB / g (sensitivity divisor)
    pub fn sensitivity(self) -> f32 {
        match self {
            AccelerometerRange::G3 => 10920.0,
            AccelerometerRange::G6 => 5460.0,
            AccelerometerRange::G12 => 2730.0,
            AccelerometerRange::G24 => 1365.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccelerometerOutputDataRate {
    Hz12_5,
    Hz25,
    Hz50,
    Hz100,
    Hz200,
    Hz400,
    Hz800,
    Hz1600,
}

impl AccelerometerOutputDataRate {
    pub fn register_value(self) -> u8 {
        match self {
            AccelerometerOutputDataRate::Hz12_5 => 0x5,
            AccelerometerOutputDataRate::Hz25 => 0x6,
            AccelerometerOutputDataRate::Hz50 => 0x7,
            AccelerometerOutputDataRate::Hz100 => 0x8,
            AccelerometerOutputDataRate::Hz200 => 0x9,
            AccelerometerOutputDataRate::Hz400 => 0xA,
            AccelerometerOutputDataRate::Hz800 => 0xB,
            AccelerometerOutputDataRate::Hz1600 => 0xC,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccelerometerPowerMode {
    Active,
    Suspend,
}

impl AccelerometerPowerMode {
    pub fn register_value(self) -> u8 {
        match self {
            AccelerometerPowerMode::Active => 0x0,
            AccelerometerPowerMode::Suspend => 0x3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccelerometerPowerControl {
    Off,
    On,
}

impl AccelerometerPowerControl {
    pub fn register_value(self) -> u8 {
        match self {
            AccelerometerPowerControl::Off => 0x0,
            AccelerometerPowerControl::On => 0x4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccelerometerBandwidth {
    OSR4,
    OSR2,
    Normal
}

impl AccelerometerBandwidth {
    const POSITION: u8 = 4;

    pub fn register_value(self) -> u8 {
        let value = match self {
            AccelerometerBandwidth::OSR4 => 0x8,
            AccelerometerBandwidth::OSR2 => 0x9,
            AccelerometerBandwidth::Normal => 0xA,
        };

        value << Self::POSITION
    }
}
