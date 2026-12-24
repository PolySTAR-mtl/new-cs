use crate::decoder::Decoder;

use super::protocol::{DR16_PROTOCOL, PROTOCOL_FIELDS_COUNT};

pub const DR16_DECODER: Decoder<PROTOCOL_FIELDS_COUNT> = Decoder::new(&DR16_PROTOCOL);
