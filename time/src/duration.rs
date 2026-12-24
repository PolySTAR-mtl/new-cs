use crate::clocks::SYSTICK_FREQUENCY_HZ;
use fugit;

pub type Duration = fugit::Duration<u32, 1, SYSTICK_FREQUENCY_HZ>;
