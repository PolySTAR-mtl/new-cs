use crate::decoder::{
    DecodedField,
    DecodeError,
    Decoder
};

use crate::encoder::{
    Encoder
};

use crate::motors::{
    EncodedCommand,
    Motor,
};

use crate::units::{
    Bytes
};

use super::c610_protocols::{
    C610FeedbackProtocol,
    C610CommandProtocol,
    FEEDBACK_FIELD_COUNT,
    COMMAND_FIELD_COUNT
};

pub struct C610Motor {
    motor_id: u8,
}

impl C610Motor {
    pub const fn new(motor_id: u8) -> Self {
        assert!(motor_id >= 1 && motor_id <= 8, "C610 motor id must be between 1 and 8");

        Self {
            motor_id: motor_id,
        }
    }
}

impl Motor for C610Motor {
    type Feedback = C610FeedbackProtocol;
    type Command = C610CommandProtocol;

    fn decode(&self, frame: &[u8]) -> Result<[DecodedField; FEEDBACK_FIELD_COUNT], DecodeError> {
        Decoder::<C610FeedbackProtocol>::decode(frame)
    }
    
    fn encode(&self, fields: &[DecodedField; COMMAND_FIELD_COUNT]) -> EncodedCommand {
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
           &Encoder::<C610CommandProtocol>::encode(fields)
        )
    }
}