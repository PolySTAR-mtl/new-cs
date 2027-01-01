use crate::decoder::{
    Decoder,
    DecodedField,
    DecodeError
};

use crate::encoder::{
    Encoder,
};

use crate::motors::{
    EncodedCommand,
    Motor,
};

use crate::units::{
    Bytes
};

use super::c610_protocols::{
    FEEDBACK_FIELD_COUNT,
    COMMAND_FIELD_COUNT,
    FEEDBACK_PROTOCOL,
    COMMAND_PROTOCOL,
};

pub struct C610Motor {
    motor_id: u8,
    decoder: Decoder<FEEDBACK_FIELD_COUNT>,
    encoder: Encoder<COMMAND_FIELD_COUNT>,
}

impl C610Motor {
    pub const fn new(motor_id: u8) -> Self {
        assert!(motor_id >= 1 && motor_id <= 8, "C610 motor id must be between 1 and 8");

        Self {
            motor_id: motor_id,
            decoder: Decoder::new(&FEEDBACK_PROTOCOL),
            encoder: Encoder::new(&COMMAND_PROTOCOL)
        }
    }
}

impl Motor<FEEDBACK_FIELD_COUNT, COMMAND_FIELD_COUNT> for C610Motor {
    fn decode(&self, frame: &[u8]) -> Result<[DecodedField; FEEDBACK_FIELD_COUNT], DecodeError> {
        self.decoder.decode(frame)
    }
    
    fn encode(&self, named_value: &[DecodedField; COMMAND_FIELD_COUNT]) -> EncodedCommand {
        let byte_offset: Bytes = Bytes::new((self.motor_id as usize - 1) % 4);
        let packet_id: i16;

        if self.motor_id <= 4 {
            packet_id = 0x200;
        } else {
            packet_id = 0x1FF;
        }

        EncodedCommand::new(
            packet_id, 
            byte_offset, 
            self.encoder.encode(named_value)
        )
    }
}