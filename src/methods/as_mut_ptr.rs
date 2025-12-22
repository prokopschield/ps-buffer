use crate::Buffer;

impl Buffer {
    #[inline]
    pub const fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr
    }
}
