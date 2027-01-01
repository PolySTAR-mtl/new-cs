use super::field::{
    Field,
};

pub struct Protocol {
    frame_size: usize,
    fields: &'static [Field]
}

impl Protocol {
    pub const fn new(frame_size: usize, fields: &'static [Field]) -> Self {
        Self {
            frame_size: frame_size,
            fields: fields
        }
    }

    pub fn get_frame_size_in_bytes(self) -> usize {
        self.frame_size
    }

    pub fn get_fields(self) -> &'static [Field] {
        self.fields
    }

}