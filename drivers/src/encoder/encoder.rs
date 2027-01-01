use core::marker::PhantomData;

use crate::decoder::{DecodedField, Value};
use crate::protocol::{Encoding, Endianness, Field, Protocol};

pub struct Encoder<P: Protocol> {
    _marker: PhantomData<P>,
}

impl<P: Protocol> Encoder<P> {
    pub fn encode(fields: &P::Fields) -> P::Frame {
        let mut frame = P::ZERO;
        let out = frame.as_mut();
        let values = fields.as_ref();

        for (i, field) in values.iter().enumerate() {
            let field_info = &P::FIELDS[i];
            let offset_bytes = field_info.get_offset_in_bits() / 8;
            let size_bytes = (field_info.get_size_in_bits() + 7) / 8;

            match field.value {
                Value::Unsigned(u64_value) => {
                    Self::encode_unsigned(
                        field_info,
                        u64_value,
                        offset_bytes,
                        size_bytes,
                        out,
                    );
                }
                Value::Signed(signed_value) => {
                    Self::encode_signed(
                        field_info,
                        signed_value,
                        offset_bytes,
                        size_bytes,
                        out,
                    );
                }
                Value::Centered(centered_value) => {
                    Self::encode_centered(
                        field_info,
                        centered_value,
                        offset_bytes,
                        size_bytes,
                        out,
                    );
                }
                Value::Boolean(bool_value) => {
                    Self::encode_boolean(field_info, bool_value, out);
                }
                Value::Bitmask(bitmask_value) => {
                    Self::encode_bitmask(values, bitmask_value, out);
                }
            }
        }

        frame
    }

    fn encode_unsigned(
        field_info: &Field,
        u64_value: u64,
        offset_bytes: usize,
        size_bytes: usize,
        output: &mut [u8],
    ) {
        let size_bits = field_info.get_size_in_bits();
        let n = output.len();

        match field_info.get_endianness() {
            Endianness::Little => {
                for byte_idx in 0..size_bytes.min((n + 7) / 8) {
                    let abs_byte_idx = offset_bytes + byte_idx;
                    if abs_byte_idx >= n {
                        break;
                    }

                    let bit_shift = (byte_idx % 8) * 8;
                    let mask = (1u64 << size_bits.min(64)) - 1;
                    output[abs_byte_idx] |= ((u64_value & mask) >> bit_shift) as u8 & 0xFF;
                }
            }
            Endianness::Big => {
                for byte_idx in 0..size_bytes.min((n + 7) / 8) {
                    let abs_byte_idx = offset_bytes + byte_idx;
                    if abs_byte_idx >= n {
                        break;
                    }

                    output[abs_byte_idx] |=
                        (u64_value >> (size_bits.saturating_sub(8) * byte_idx)) as u8 & 0xFF;
                }
            }
        }
    }

    fn encode_signed(
        field_info: &Field,
        signed_value: i64,
        offset_bytes: usize,
        size_bytes: usize,
        output: &mut [u8],
    ) {
        let size_bits = field_info.get_size_in_bits();
        let n = output.len();

        // Convert to unsigned by masking with sign extension if negative
        let mask: u64 = (1u64 << size_bits.saturating_sub(1)) - 1;
        let unsigned_value = if signed_value < 0 {
            (!mask) | ((signed_value >> (size_bits.min(63) - 1)) as u64 & mask)
        } else {
            (signed_value as u64) & mask
        };

        for byte_idx in 0..size_bytes.min((n + 7) / 8) {
            let abs_byte_idx = offset_bytes + byte_idx;
            if abs_byte_idx >= n {
                break;
            }

            let bit_shift = (byte_idx % 8) * 8;
            output[abs_byte_idx] = (unsigned_value >> bit_shift) as u8 & 0xFF;
        }
    }

    fn encode_centered(
        field_info: &Field,
        centered_value: i64,
        offset_bytes: usize,
        size_bytes: usize,
        output: &mut [u8],
    ) {
        let encoding = field_info.get_encoding();
        if let Encoding::Centered(center) = encoding {
            let offset_value = centered_value - center as i64;

            // Use the signed encoder for the offset value
            Self::encode_signed(field_info, offset_value, offset_bytes, size_bytes, output);
        }
    }

    fn encode_boolean(field_info: &Field, bool_value: bool, output: &mut [u8]) {
        let byte_pos = field_info.get_offset_in_bits() / 8;
        let bit_width = field_info.get_size_in_bits();
        let n = output.len();

        if byte_pos < n && bit_width > 0 {
            // Set only the relevant bits in this byte
            let bit_offset = field_info.get_offset_in_bits() % 8;
            output[byte_pos] |=
                ((if bool_value { 1 } else { 0u8 }) << (7 - bit_offset)) & ((1u8 << bit_width) - 1);
        }
    }

    fn encode_bitmask(fields: &[DecodedField], bitmask_value: u64, output: &mut [u8]) {
        // Set only bits that are actually set in bitmask_value, no clearing
        for (i, field) in fields.iter().enumerate() {
            let field_info = &P::FIELDS[i];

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
