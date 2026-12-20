use ps_range::PartialRangeExt;

use crate::SharedBuffer;

impl SharedBuffer {
    /// Returns a [`SharedBuffer`] viewing `range` of this view, clamping
    /// indices to valid bounds.
    ///
    /// The returned [`SharedBuffer`] shares the allocation of this one; no
    /// bytes are copied. Its pointer, as returned by [`Buffer::as_ptr`], is not
    /// guaranteed to be aligned.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ps_buffer::{BufferError, ToBuffer};
    /// let shared = "Hello, world!".to_buffer()?.share();
    /// let world = shared.slice_shared(7..12);
    ///
    /// drop(shared);
    ///
    /// assert_eq!(world.slice(..), b"world");
    /// # Ok::<(), BufferError>(())
    /// ```
    ///
    /// [`Buffer::as_ptr`]: crate::Buffer::as_ptr
    #[must_use]
    pub fn slice_shared(&self, range: impl PartialRangeExt) -> Self {
        let range = range.clamp_right_exclusive(self.len());
        let mut view = self.clone();

        view.truncate(range.end).advance(range.start);

        view
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{BufferError, ToBuffer};

    #[test]
    fn views_range() -> Result<(), BufferError> {
        let shared = "Hello, world!".to_buffer()?.share();

        assert_eq!(shared.slice_shared(7..12).slice(..), b"world");
        assert_eq!(shared.slice_shared(7..=11).slice(..), b"world");
        assert_eq!(shared.slice_shared(..5).slice(..), b"Hello");
        assert_eq!(shared.slice_shared(7..).slice(..), b"world!");
        assert_eq!(shared.slice_shared(..).slice(..), b"Hello, world!");

        Ok(())
    }

    #[test]
    fn shares_allocation() -> Result<(), BufferError> {
        let shared = "Hello, world!".to_buffer()?.share();
        let view = shared.slice_shared(7..12);

        assert_eq!(view.as_ptr(), shared.as_ptr().wrapping_add(7));
        assert_eq!(Arc::strong_count(&shared.arc), 2);
        assert!(Arc::ptr_eq(&shared.arc, &view.arc));

        Ok(())
    }

    #[test]
    fn clamps() -> Result<(), BufferError> {
        let shared = "Hello, world!".to_buffer()?.share();

        assert_eq!(shared.slice_shared(7..100).slice(..), b"world!");
        assert!(shared.slice_shared(20..30).is_empty());
        assert!(shared.slice_shared(13..).is_empty());

        Ok(())
    }

    #[test]
    fn composes() -> Result<(), BufferError> {
        let shared = "Hello, world!".to_buffer()?.share();
        let view = shared.slice_shared(7..).slice_shared(1..4);

        assert_eq!(view.slice(..), b"orl");
        assert_eq!(view.as_ptr(), shared.as_ptr().wrapping_add(8));

        Ok(())
    }

    #[test]
    fn outlives_parent() -> Result<(), BufferError> {
        let shared = "Hello, world!".to_buffer()?.share();
        let view = shared.slice_shared(7..12);

        drop(shared);

        assert_eq!(view.slice(..), b"world");

        Ok(())
    }
}
