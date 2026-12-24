use crate::decoder::{DecodedField, Value};
use crate::protocol::{Encoding, Endianness, Field, Protocol};

pub struct Encoder<const N: usize> {
    protocol: &'static Protocol<N>,
}

impl<const N: usize> Encoder<N> {
    pub const fn new(protocol: &'static Protocol<N>) -> Self {
        Self { protocol }
    }

    pub fn encode(&self, fields: &[DecodedField; N]) -> [u8; N] {
        let mut result = [0u8; N];

        for (i, field) in fields.iter().enumerate() {
            let field_info = &self.protocol.get_fields()[i];
            let offset_bytes = field_info.get_offset_in_bits() / 8;
            let size_bytes = (field_info.get_size_in_bits() + 7) / 8;

            match field.value {
                Value::Unsigned(u64_value) => {
                    self.encode_unsigned(
                        field_info,
                        u64_value,
                        offset_bytes,
                        size_bytes,
                        &mut result,
                    );
                }
                Value::Signed(signed_value) => {
                    self.encode_signed(
                        field_info,
                        signed_value,
                        offset_bytes,
                        size_bytes,
                        &mut result,
                    );
                }
                Value::Centered(centered_value) => {
                    self.encode_centered(
                        field_info,
                        centered_value,
                        offset_bytes,
                        size_bytes,
                        &mut result,
                    );
                }
                Value::Boolean(bool_value) => {
                    self.encode_boolean(field_info, bool_value, &mut result);
                }
                Value::Bitmask(bitmask_value) => {
                    self.encode_bitmask(fields, bitmask_value, &mut result);
                }
            }
        }

        result
    }

    fn encode_unsigned(
        &self,
        field_info: &Field,
        u64_value: u64,
        offset_bytes: usize,
        size_bytes: usize,
        output: &mut [u8; N],
    ) {
        let size_bits = field_info.get_size_in_bits();

        match field_info.get_endianness() {
            Endianness::Little => {
                for byte_idx in 0..size_bytes.min((N + 7) / 8) {
                    let abs_byte_idx = offset_bytes + byte_idx;
                    if abs_byte_idx >= N {
                        break;
                    }

                    let bit_shift = (byte_idx % 8) * 8;
                    let mask = (1u64 << size_bits.min(64)) - 1;
                    output[abs_byte_idx] |= ((u64_value & mask) >> bit_shift) as u8 & 0xFF;
                }
            }
            Endianness::Big => {
                for byte_idx in 0..size_bytes.min((N + 7) / 8) {
                    let abs_byte_idx = offset_bytes + byte_idx;
                    if abs_byte_idx >= N {
                        break;
                    }

                    output[abs_byte_idx] |=
                        (u64_value >> (size_bits.saturating_sub(8) * byte_idx)) as u8 & 0xFF;
                }
            }
        }
    }

    fn encode_signed(
        &self,
        field_info: &Field,
        signed_value: i64,
        offset_bytes: usize,
        size_bytes: usize,
        output: &mut [u8; N],
    ) {
        let size_bits = field_info.get_size_in_bits();

        // Convert to unsigned by masking with sign extension if negative
        let mask: u64 = (1u64 << size_bits.saturating_sub(1)) - 1;
        let unsigned_value = if signed_value < 0 {
            (!mask) | ((signed_value >> (size_bits.min(63) - 1)) as u64 & mask)
        } else {
            (signed_value as u64) & mask
        };

        for byte_idx in 0..size_bytes.min((N + 7) / 8) {
            let abs_byte_idx = offset_bytes + byte_idx;
            if abs_byte_idx >= N {
                break;
            }

            let bit_shift = (byte_idx % 8) * 8;
            output[abs_byte_idx] = (unsigned_value >> bit_shift) as u8 & 0xFF;
        }
    }

    fn encode_centered(
        &self,
        field_info: &Field,
        centered_value: i64,
        offset_bytes: usize,
        size_bytes: usize,
        output: &mut [u8; N],
    ) {
        let encoding = field_info.get_encoding();
        if let Encoding::Centered(center) = encoding {
            let offset_value = centered_value - center as i64;

            // Use the signed encoder for the offset value
            self.encode_signed(field_info, offset_value, offset_bytes, size_bytes, output);
        }
    }

    fn encode_boolean(&self, field_info: &Field, bool_value: bool, output: &mut [u8; N]) {
        let byte_pos = field_info.get_offset_in_bits() / 8;
        let bit_width = field_info.get_size_in_bits();

        if byte_pos < N && bit_width > 0 {
            // Set only the relevant bits in this byte
            let bit_offset = field_info.get_offset_in_bits() % 8;
            output[byte_pos] |=
                ((if bool_value { 1 } else { 0u8 }) << (7 - bit_offset)) & ((1u8 << bit_width) - 1);
        }
    }

    fn encode_bitmask(&self, fields: &[DecodedField; N], bitmask_value: u64, output: &mut [u8; N]) {
        // Set only bits that are actually set in bitmask_value, no clearing
        for (i, field) in fields.iter().enumerate() {
            let field_info = &self.protocol.get_fields()[i];

            if field.name == "" {
                continue;
            }

            let offset_bits = field_info.get_offset_in_bits();
            let size_bits = field_info.get_size_in_bits();

            // Only process bits within the field's range that are set in bitmask_value
            for bit_idx in 0..size_bits.min(64) {
                let global_bit = offset_bits + bit_idx;

                if global_bit < 64 && (bitmask_value & (1u64 << global_bit)) != 0 {
                    let byte_idx = global_bit / 8;
                    let bit_in_byte = global_bit % 8;
                    output[byte_idx] |= 1u8 << (7 - bit_in_byte);
                }
            }
        }
    }
}
