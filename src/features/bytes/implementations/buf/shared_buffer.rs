use bytes::Buf;

use crate::SharedBuffer;

impl Buf for SharedBuffer {
    fn remaining(&self) -> usize {
        self.buffer.length
    }

    fn chunk(&self) -> &[u8] {
        self
    }

    /// Advances the cursor of this [`SharedBuffer`] by `cnt` bytes without
    /// copying its contents.
    ///
    /// Does not panic: if `cnt` exceeds [`Buf::remaining`], the cursor is
    /// advanced to the end of the buffer.
    ///
    /// Only this [`SharedBuffer`] is affected; its clones keep their own
    /// cursors. After advancing, the pointer returned by [`Buffer::as_ptr`] is
    /// no longer guaranteed to be aligned.
    ///
    /// [`Buffer::as_ptr`]: crate::Buffer::as_ptr
    fn advance(&mut self, cnt: usize) {
        let cnt = cnt.min(self.buffer.length);

        self.buffer.ptr = self.buffer.ptr.wrapping_add(cnt);
        self.buffer.length -= cnt;
        self.buffer.capacity = self.buffer.capacity.saturating_sub(cnt);
    }
}

#[cfg(test)]
mod tests {
    use bytes::Buf;

    use crate::{BufferError, SharedBuffer, ToBuffer};

    #[test]
    fn advance_moves_cursor() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();

        assert_eq!(shared.remaining(), 13);

        shared.advance(7);

        assert_eq!(shared.chunk(), b"world!");
        assert_eq!(shared.remaining(), 6);

        Ok(())
    }

    #[test]
    fn advance_clamps() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let mut empty = SharedBuffer::default();

        shared.advance(usize::MAX);
        empty.advance(usize::MAX);

        assert_eq!(shared.remaining(), 0);
        assert_eq!(shared.chunk(), []);

        assert_eq!(empty.remaining(), 0);
        assert_eq!(empty.chunk(), []);

        Ok(())
    }

    #[test]
    fn clones_are_independent() -> Result<(), BufferError> {
        let shared = "Hello, world!".to_buffer()?.share();
        let mut clone = shared.clone();

        clone.advance(7);

        assert_eq!(clone.chunk(), b"world!");
        assert_eq!(shared.chunk(), b"Hello, world!");

        drop(clone);

        assert_eq!(shared.chunk(), b"Hello, world!");

        Ok(())
    }

    #[test]
    fn reads_via_buf() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let mut word = [0u8; 4];

        assert_eq!(shared.get_u8(), b'H');

        shared.copy_to_slice(&mut word);

        assert_eq!(&word, b"ello");
        assert_eq!(shared.chunk(), b", world!");

        Ok(())
    }
}
