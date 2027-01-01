use crate::{
    decoder::{DecodedField, Value}, protocol::{Encoding, Endianness, Field, Protocol, validate_fields}, units::Bytes,
};

pub enum ProtocolFieldIndex {
    RightJoyStickX = 0,
    RightJoyStickY,
    LeftJoyStickX,
    LeftJoyStickY,
    RightSwitch,
    LeftSwitch,
    MouseX,
    MouseY,
    MouseZ,
    MouseLeftButton,
    MouseRightButton,
    Keyboard,
    Wheel,
}

const CENTER: i16 = 1024;

const PROTOCOL_FIELDS_COUNT: usize = 13;
const PROTOCOL_FIELDS: [Field; PROTOCOL_FIELDS_COUNT] = [
    Field::new(
        "right_joystick_x",
        0,
        11,
        Encoding::Centered(CENTER),
        Endianness::Little,
    ),
    Field::new(
        "right_joystick_y",
        11,
        11,
        Encoding::Centered(CENTER),
        Endianness::Little,
    ),
    Field::new(
        "left_joystick_x",
        22,
        11,
        Encoding::Centered(CENTER),
        Endianness::Little,
    ),
    Field::new(
        "left_joystick_y",
        33,
        11,
        Encoding::Centered(CENTER),
        Endianness::Little,
    ),
    Field::new(
        "right_switch",
        44,
        2,
        Encoding::Unsigned,
        Endianness::Little,
    ),
    Field::new("left_switch", 46, 2, Encoding::Unsigned, Endianness::Little),
    Field::new("mouse_x", 48, 16, Encoding::Signed, Endianness::Little),
    Field::new("mouse_y", 64, 16, Encoding::Signed, Endianness::Little),
    Field::new("mouse_z", 80, 16, Encoding::Signed, Endianness::Little),
    Field::new(
        "mouse_left_button",
        96,
        8,
        Encoding::Boolean,
        Endianness::Little,
    ),
    Field::new(
        "mouse_right_button",
        104,
        8,
        Encoding::Boolean,
        Endianness::Little,
    ),
    Field::new("keyboard", 112, 16, Encoding::Bitmask, Endianness::Little),
    Field::new(
        "wheel",
        128,
        16,
        Encoding::Centered(CENTER),
        Endianness::Little,
    ),
];

const FRAME_SIZE: Bytes = Bytes::new(18);

pub struct DR16Protocol;

const BLANK_FIELD: DecodedField = DecodedField {
    name: "",
    value: Value::Unsigned(0),
};

impl Protocol for DR16Protocol {
    type Frame = [u8; FRAME_SIZE.value()];
    type Fields = [DecodedField; PROTOCOL_FIELDS.len()];
    const FIELDS: &'static [Field] = &PROTOCOL_FIELDS;
    const FRAME_SIZE: Bytes = FRAME_SIZE;
    const ZERO: Self::Frame = [0u8; FRAME_SIZE.value()];
    const BLANK_FIELDS: Self::Fields = [BLANK_FIELD; PROTOCOL_FIELDS.len()];
}

const _: () = match validate_fields(DR16Protocol::FIELDS, DR16Protocol::FRAME_SIZE) {
    Ok(()) => (),
    Err(_) => panic!("Invalid DR16Protocol definition"),
};