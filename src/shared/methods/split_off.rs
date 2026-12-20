use crate::SharedBuffer;

impl SharedBuffer {
    /// Splits this view in two at index `at` without copying.
    ///
    /// Returns a [`SharedBuffer`] viewing the bytes from `at` onwards; this
    /// view keeps the bytes before `at`. If `at` exceeds the length of this
    /// view, the returned [`SharedBuffer`] is empty and this view is unchanged.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ps_buffer::{BufferError, ToBuffer};
    /// let mut shared = "Hello, world!".to_buffer()?.share();
    /// let tail = shared.split_off(5);
    ///
    /// assert_eq!(shared.slice(..), b"Hello");
    /// assert_eq!(tail.slice(..), b", world!");
    /// # Ok::<(), BufferError>(())
    /// ```
    #[must_use]
    pub fn split_off(&mut self, at: usize) -> Self {
        let tail = self.slice_shared(at..);

        self.truncate(at);

        tail
    }
}

#[cfg(test)]
mod tests {
    use crate::{BufferError, ToBuffer};

    #[test]
    fn splits() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let tail = shared.split_off(5);

        assert_eq!(shared.slice(..), b"Hello");
        assert_eq!(tail.slice(..), b", world!");

        Ok(())
    }

    #[test]
    fn splits_at_zero() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let tail = shared.split_off(0);

        assert!(shared.is_empty());
        assert_eq!(tail.slice(..), b"Hello, world!");

        Ok(())
    }

    #[test]
    fn clamps() -> Result<(), BufferError> {
        let mut shared = "Hello, world!".to_buffer()?.share();
        let tail = shared.split_off(usize::MAX);

        assert_eq!(shared.slice(..), b"Hello, world!");
        assert!(tail.is_empty());

        Ok(())
    }
}
