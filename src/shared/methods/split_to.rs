use crate::SharedBuffer;

impl SharedBuffer {
    /// Splits this view in two at index `at` without copying.
    ///
    /// Returns a [`SharedBuffer`] viewing the bytes before `at`; this view
    /// keeps the bytes from `at` onwards. If `at` exceeds the length of this
    /// view, the returned [`SharedBuffer`] views all of it and this view
    /// becomes empty.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ps_buffer::{BufferError, ToBuffer};
    /// let mut shared = "Hello, world!".to_buffer()?.share();
    /// let head = shared.split_to(5);
    ///
    /// assert_eq!(head.slice(..), b"Hello");
    /// assert_eq!(shared.slice(..), b", world!");
    /// # Ok::<(), BufferError>(())
    /// ```
    #[must_use]
    pub fn split_to(&mut self, at: usize) -> Self {
        let head = self.slice_shared(..at);

        self.advance(at);

        head
    }
}

#[cfg(test)]
mod tests {
    use crate::{BufferError, ToBuffer};

    #[test]
    fn splits() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let head = shared.split_to(5);

        assert_eq!(head.slice(..), b"Hello");
        assert_eq!(shared.slice(..), b", world!");

        Ok(())
    }

    #[test]
    fn splits_at_zero() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let head = shared.split_to(0);

        assert!(head.is_empty());
        assert_eq!(shared.slice(..), b"Hello, world!");

        Ok(())
    }

    #[test]
    fn clamps() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let head = shared.split_to(usize::MAX);

        assert_eq!(head.slice(..), b"Hello, world!");
        assert!(shared.is_empty());

        Ok(())
    }
}
