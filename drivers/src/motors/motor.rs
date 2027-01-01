use crate::decoder::{
    DecodeError
};

use crate::protocol::{
    Protocol
};

use crate::units::{
    Bytes
};

pub const MAX_PACKET_SIZE: Bytes = Bytes::new(8);

pub struct EncodedCommand{
    packet_id: i16,
    byte_offset: Bytes,
    data: [u8; MAX_PACKET_SIZE.value()]
}

impl EncodedCommand {
    pub fn new(packet_id: i16, byte_offset: Bytes, bytes: &[u8]) -> Self {
        assert!(
            byte_offset.value() + bytes.len() <= MAX_PACKET_SIZE.value(),
         "The encoded commend size is not suitable"
        );

        let mut data: [u8; MAX_PACKET_SIZE.value()] = [0; MAX_PACKET_SIZE.value()];
        data[..bytes.len()].copy_from_slice(bytes);

        Self { packet_id, byte_offset, data: data }
    }

    pub fn get_packet_id(&self) -> i16 {
        self.packet_id
    }

    pub fn get_byte_offset(&self) -> Bytes {
        self.byte_offset
    }

    pub fn get_data(&self) -> &[u8] {
        &self.data
    }
}


pub trait Motor
{
    type Feedback: Protocol; // What the motor *** DRIVER *** receives
    type Command: Protocol;  // What the motor *** DRIVER *** sends

    fn decode(&self, frame: &[u8]) -> Result<<Self::Feedback as Protocol>::Fields, DecodeError>;
    fn encode(&self, fields: &<Self::Command as Protocol>::Fields) -> EncodedCommand;
}