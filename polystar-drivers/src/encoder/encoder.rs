use crate::protocol::{
    Protocol,
    DecodedField
};

pub struct Encoder<const N: usize> {
    protocol: &'static Protocol<N>
}

impl<const N: usize> Encoder<N> {

    pub fn new(protocol: &'static Protocol<N>) -> Self {
        Self {
            protocol
        }
    }

    pub fn encode(field: DecodedField) -> [u8] {
        match field.value {
            Unsigned(u64) => 
                for index in 0..8 {

                },
            Signed(i64) => 
                for index in 0..8 {

                },
            Centered(i64) => 
                for index in 0..8 {

                },
            Boolean(bool) => {

            },
            Bitmask(u64) => 
                for index in 0..8 {

                },
        }
    }

}
