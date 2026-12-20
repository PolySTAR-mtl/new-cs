use super::protocol::{
    PROTOCOL_FIELDS_COUNT,
    DR16_PROTOCOL,
};

use crate::encoder::Encoder;

pub const DR16_ENCODER: Encoder<PROTOCOL_FIELDS_COUNT> = Encoder::new(&DR16_PROTOCOL);