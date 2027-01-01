use crate::protocol::{
    Protocol,
    Field,
    Encoding,
    Endianness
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

pub static FEEDBACK_PROTOCOL: Protocol<FEEDBACK_FIELD_COUNT> =
    match Protocol::new(&FEEDBACK_FIELDS, FEEDBACK_FRAME_SIZE) {
        Ok(protocol) => protocol,
        Err(_) => panic!("Invalid C610 feedback protocol!"),
    };

pub static COMMAND_PROTOCOL: Protocol<COMMAND_FIELD_COUNT> =
    match Protocol::new(&COMMAND_FIELDS, COMMAND_FRAME_SIZE) {
        Ok(protocol) => protocol,
        Err(_) => panic!("Invalid C610 command protocol!"),
    };