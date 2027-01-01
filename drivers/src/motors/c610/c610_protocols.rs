use crate::decoder::{
    DecodedField,
    Value
};

use crate::protocol::{
    Field,
    Encoding,
    Endianness,
    Protocol,
    validate_fields
};

use crate::units::{
    Bytes
};

pub const FEEDBACK_FIELD_COUNT: usize = 3;
pub const COMMAND_FIELD_COUNT: usize = 1;

pub const FEEDBACK_FRAME_SIZE: Bytes = Bytes::new(8);
pub const COMMAND_FRAME_SIZE: Bytes = Bytes::new(2); 

const FEEDBACK_FIELDS: [Field; FEEDBACK_FIELD_COUNT] = [
    Field::new(
        "rotor_angle", 
        0, 
        16, 
        Encoding::Unsigned, 
        Endianness::Big
    ),
    Field::new(
        "rotor_speed", 
        16, 
        16, 
        Encoding::Signed, 
        Endianness::Big
    ),
    Field::new(
        "output_torque", 
        32, 
        16, 
        Encoding::Signed, 
        Endianness::Big
    ),
];

const COMMAND_FIELDS: [Field; COMMAND_FIELD_COUNT] =[
    Field::new(
        "current", 
        0, 
        16, 
        Encoding::Signed, 
        Endianness::Big
    )
];

const BLANK_FIELD: DecodedField = DecodedField {
    name: "",
    value: Value::Signed(0)
};

pub struct C610FeedbackProtocol;

impl Protocol for C610FeedbackProtocol {
    type Frame = [u8; FEEDBACK_FRAME_SIZE.value()];
    type Fields = [DecodedField; FEEDBACK_FIELD_COUNT];
    const FIELDS: &'static [Field] = &FEEDBACK_FIELDS;
    const FRAME_SIZE: Bytes = FEEDBACK_FRAME_SIZE;
    const ZERO: Self::Frame = [0; FEEDBACK_FRAME_SIZE.value()];
    const BLANK_FIELDS: Self::Fields = [BLANK_FIELD; FEEDBACK_FIELD_COUNT];
}

pub struct C610CommandProtocol;

impl Protocol for C610CommandProtocol {
    type Frame = [u8; COMMAND_FRAME_SIZE.value()];
    type Fields = [DecodedField; COMMAND_FIELD_COUNT];
    const FIELDS: &'static [Field] = &COMMAND_FIELDS;
    const FRAME_SIZE: Bytes = COMMAND_FRAME_SIZE;
    const ZERO: Self::Frame = [0; COMMAND_FRAME_SIZE.value()];
    const BLANK_FIELDS: Self::Fields = [BLANK_FIELD; COMMAND_FIELD_COUNT];
}

const _: () = match validate_fields(C610FeedbackProtocol::FIELDS, C610FeedbackProtocol::FRAME_SIZE) {
    Ok(()) => (),
    Err(_) => panic!("Invalid C610FeedbackProtocol definition"),
};

const _: () = match validate_fields(C610CommandProtocol::FIELDS, C610CommandProtocol::FRAME_SIZE) {
    Ok(()) => (),
    Err(_) => panic!("Invalid C610CommandProtocol definition"),
};