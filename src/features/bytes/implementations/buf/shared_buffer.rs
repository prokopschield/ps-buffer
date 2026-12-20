use bytes::Buf;

use crate::SharedBuffer;

impl Buf for SharedBuffer {
    fn remaining(&self) -> usize {
        self.len()
    }

    fn chunk(&self) -> &[u8] {
        self
    }

    /// Advances the cursor of this [`SharedBuffer`] by `cnt` bytes without
    /// copying its contents.
    ///
    /// Delegates to [`SharedBuffer::advance`], which does not panic: if `cnt`
    /// exceeds [`Buf::remaining`], the cursor is advanced to the end of the
    /// buffer.
    fn advance(&mut self, cnt: usize) {
        Self::advance(self, cnt);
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

        Buf::advance(&mut shared, 7);

        assert_eq!(shared.chunk(), b"world!");
        assert_eq!(shared.remaining(), 6);

        Ok(())
    }

    #[test]
    fn advance_clamps() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let mut empty = SharedBuffer::default();

        Buf::advance(&mut shared, usize::MAX);
        Buf::advance(&mut empty, usize::MAX);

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

        Buf::advance(&mut clone, 7);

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
