use super::protocol::{DR16_PROTOCOL, PROTOCOL_FIELDS_COUNT};

use crate::encoder::Encoder;

pub const DR16_ENCODER: Encoder<PROTOCOL_FIELDS_COUNT> = Encoder::new(&DR16_PROTOCOL);
