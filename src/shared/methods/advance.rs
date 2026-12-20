use crate::SharedBuffer;

impl SharedBuffer {
    /// Removes the first `num_bytes` bytes from this view without copying.
    ///
    /// If `num_bytes` exceeds the length of this view, the view becomes empty.
    ///
    /// Only this [`SharedBuffer`] is affected; its clones keep their own views.
    /// Afterwards, the pointer returned by [`Buffer::as_ptr`] is no longer
    /// guaranteed to be aligned.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ps_buffer::{BufferError, ToBuffer};
    /// let mut shared = "Hello, world!".to_buffer()?.share();
    ///
    /// shared.advance(7);
    ///
    /// assert_eq!(shared.slice(..), b"world!");
    /// # Ok::<(), BufferError>(())
    /// ```
    ///
    /// [`Buffer::as_ptr`]: crate::Buffer::as_ptr
    pub fn advance(&mut self, num_bytes: usize) -> &mut Self {
        let num_bytes = num_bytes.min(self.buffer.length);

        self.buffer.ptr = self.buffer.ptr.wrapping_add(num_bytes);
        self.buffer.length -= num_bytes;
        self.buffer.capacity = self.buffer.capacity.saturating_sub(num_bytes);

        self
    }
}

#[cfg(test)]
mod tests {
    use crate::{BufferError, SharedBuffer, ToBuffer};

    #[test]
    fn moves_start() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();

        shared.advance(7);

        assert_eq!(shared.slice(..), b"world!");
        assert_eq!(shared.len(), 6);

        Ok(())
    }

    #[test]
    fn clamps() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let mut empty = SharedBuffer::default();

        shared.advance(usize::MAX);
        empty.advance(usize::MAX);

        assert!(shared.is_empty());
        assert!(empty.is_empty());

        Ok(())
    }

    #[test]
    fn clones_are_unaffected() -> Result<(), BufferError> {
        let shared = "Hello, world!".to_buffer()?.share();
        let mut clone = shared.clone();

        clone.advance(7);

        assert_eq!(clone.slice(..), b"world!");
        assert_eq!(shared.slice(..), b"Hello, world!");

        drop(clone);

        assert_eq!(shared.slice(..), b"Hello, world!");

        Ok(())
    }
}
