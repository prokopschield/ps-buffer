use crate::SharedBuffer;

impl SharedBuffer {
    /// Shortens this view to `len` bytes without copying.
    ///
    /// Does nothing if `len` is greater than or equal to the length of this
    /// view. Only this [`SharedBuffer`] is affected; its clones keep their own
    /// views.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ps_buffer::{BufferError, ToBuffer};
    /// let mut shared = "Hello, world!".to_buffer()?.share();
    ///
    /// shared.truncate(5);
    ///
    /// assert_eq!(shared.slice(..), b"Hello");
    /// # Ok::<(), BufferError>(())
    /// ```
    pub const fn truncate(&mut self, len: usize) -> &mut Self {
        self.buffer.truncate(len);

        self
    }
}

#[cfg(test)]
mod tests {
    use crate::{BufferError, ToBuffer};

    #[test]
    fn shortens() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();

        shared.truncate(5);

        assert_eq!(shared.slice(..), b"Hello");
        assert_eq!(shared.len(), 5);

        Ok(())
    }

    #[test]
    fn ignores_larger_len() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();

        shared.truncate(usize::MAX);

        assert_eq!(shared.slice(..), b"Hello, world!");

        Ok(())
    }

    #[test]
    fn chains_with_advance() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();

        shared.truncate(12).advance(7);

        assert_eq!(shared.slice(..), b"world");

        Ok(())
    }

    #[test]
    fn clones_are_unaffected() -> Result<(), BufferError> {
        let shared = "Hello, world!".to_buffer()?.share();
        let mut clone = shared.clone();

        clone.truncate(5);

        assert_eq!(clone.slice(..), b"Hello");
        assert_eq!(shared.slice(..), b"Hello, world!");

        Ok(())
    }
}
