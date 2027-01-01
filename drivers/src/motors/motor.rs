use crate::decoder::{
    DecodedField,
    DecodeError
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

/* A driver trait that should be able to decode an input raw data extracted from
a communication protocol and encode named value into raw data to send with the said
communication protocol. For the moment, we use a CAN (or FDCAN) for the communication
protocol */
pub trait Motor<
    const FEEDBACK_FIELDS_COUNT: usize, 
    const COMMAND_FIELDS_COUNT: usize,
> 
{
    /* A method to decode an incoming raw data */
    fn decode(&self, frame: &[u8]) -> Result<[DecodedField; FEEDBACK_FIELDS_COUNT], DecodeError>;

    /* A method to encode an array of named values */
    fn encode(&self, named_value: &[DecodedField; COMMAND_FIELDS_COUNT]) -> EncodedCommand;
}