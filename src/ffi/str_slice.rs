use crate::ffi::ffi_status::FfiStatus;
use crate::ffi::slice_helper::borrow_slice;

/// Borrowed UTF-8 byte slice matching `StrSlice` in `cpp/include/str_slice.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct StrSlice {
    pub ptr: *const u8,
    pub len: usize,
}

impl StrSlice {
    /// Creates a zero-copy `StrSlice` borrowing `text`.
    ///
    /// The returned `StrSlice` must not outlive `text`.
    /// - `text`: UTF-8 string slice to expose over FFI.
    ///
    /// Example: `let view = StrSlice::from_utf8("hello");`
    pub fn from_utf8(text: &str) -> Self {
        Self {
            ptr: text.as_ptr(),
            len: text.len(),
        }
    }

    /// Borrows this `StrSlice` as a validated UTF-8 `&str`.
    ///
    /// # Safety
    /// When `self.len > 0`, `self.ptr` must point to `self.len` valid bytes that
    /// remain immutable for lifetime `'a`.
    ///
    /// Example: `let text = unsafe { slice.as_str()? };`
    pub unsafe fn as_str<'a>(&self) -> Result<&'a str, FfiStatus> {
        // SAFETY: Caller guarantees `self.ptr` is valid for `self.len` bytes for `'a`.
        let bytes = unsafe { borrow_slice(self.ptr, self.len)? };
        std::str::from_utf8(bytes).map_err(|_| FfiStatus::InvalidUtf8)
    }
}
