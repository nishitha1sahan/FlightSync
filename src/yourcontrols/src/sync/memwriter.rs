use std::alloc::{Layout, LayoutError};

pub struct MemWriter {
    start_pointer: *mut u8,
    working_pointer: *mut u8,
    layout: Layout,
}

#[allow(dead_code)]
impl MemWriter {
    pub fn new(size: usize, align: usize) -> Result<Self, LayoutError> {
        let layout = Layout::from_size_align(size, align)?;
        let pointer = unsafe { std::alloc::alloc_zeroed(layout) };
        Ok(Self {
            start_pointer: pointer,
            working_pointer: pointer,
            layout,
        })
    }

    fn write(&mut self, bytes: &[u8]) {
        // Never write past the buffer, whatever the caller was given
        let room = self.layout.size() - self.position();
        for x in bytes.iter().take(room) {
            unsafe {
                self.working_pointer.write(*x);
                self.working_pointer = self.working_pointer.offset(1);
            }
        }
    }

    pub fn write_bool(&mut self, val: bool) {
        self.write_i32(val as i32);
    }

    pub fn write_u32(&mut self, val: u32) {
        self.write(&val.to_ne_bytes());
    }

    pub fn write_i32(&mut self, val: i32) {
        self.write(&val.to_ne_bytes());
    }

    pub fn write_i64(&mut self, val: i64) {
        self.write(&val.to_ne_bytes());
    }

    pub fn write_f64(&mut self, val: f64) {
        self.write(&val.to_ne_bytes());
    }

    pub fn write_string(&mut self, val: String) {
        self.write(val.as_bytes());
    }

    pub fn write_str(&mut self, val: &str) {
        self.write(val.as_bytes());
    }

    fn position(&self) -> usize {
        self.working_pointer as usize - self.start_pointer as usize
    }

    pub fn pad(&mut self, count: isize) {
        let target = (self.position() as isize + count).clamp(0, self.layout.size() as isize);
        unsafe {
            self.working_pointer = self.start_pointer.offset(target);
        }
    }

    pub fn get_data_location(&self) -> *const u8 {
        self.start_pointer
    }

    pub fn deallocate(&mut self) {
        unsafe {
            std::alloc::dealloc(self.start_pointer, self.layout);
        }
    }
}

impl Drop for MemWriter {
    fn drop(&mut self) {
        self.deallocate();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_padding_stop_at_the_end_of_the_buffer() {
        let mut writer = MemWriter::new(8, 4).unwrap();
        writer.write_str("123456");
        writer.write_str("abcdef");
        writer.pad(100);
        writer.write_i32(7);
        assert_eq!(writer.position(), 8);
        let data = unsafe { std::slice::from_raw_parts(writer.get_data_location(), 8) };
        assert_eq!(data, b"123456ab");
    }
}
