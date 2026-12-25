use std::mem;
use std::ptr;

use crate::ffi::cpp_array_bindings::cpp_free_point2d_array;
use crate::ffi::ffi_status::FfiStatus;
use crate::ffi::point2d::Point2D;
use crate::ffi::slice_helper::borrow_slice;

/// Owned heap array descriptor matching `Point2DArray` in `cpp/include/point2d_array.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Point2DArray {
    pub ptr: *mut Point2D,
    pub len: usize,
    pub cap: usize,
}

impl Point2DArray {
    /// Returns an empty `Point2DArray` with a null pointer and zero length/capacity.
    ///
    /// Example: `let empty = Point2DArray::empty();`
    pub const fn empty() -> Self {
        Self {
            ptr: ptr::null_mut(),
            len: 0,
            cap: 0,
        }
    }

    /// Transfers ownership of a Rust `Vec<Point2D>` into a `Point2DArray` for FFI return.
    ///
    /// Must later be reclaimed with `rust_free_point2d_array`.
    /// - `points`: Owned vector of points.
    ///
    /// Example: `let raw = Point2DArray::from_vec(vec![Point2D::new(1.0, 2.0)]);`
    pub fn from_vec(mut points: Vec<Point2D>) -> Self {
        if points.is_empty() {
            return Self::empty();
        }

        let array = Self {
            ptr: points.as_mut_ptr(),
            len: points.len(),
            cap: points.capacity(),
        };
        mem::forget(points);
        array
    }

    /// Reclaims and drops a `Point2DArray` previously created by `Point2DArray::from_vec`.
    ///
    /// # Safety
    /// `self` must either be empty (`ptr.is_null()` or `cap == 0`) or a live descriptor
    /// returned by `Point2DArray::from_vec` that has not already been freed.
    pub unsafe fn drop_rust_owned(self) {
        if self.ptr.is_null() || self.cap == 0 {
            return;
        }
        // SAFETY: `ptr`, `len`, and `cap` originated from `Vec<Point2D>` in `from_vec`.
        unsafe {
            drop(Vec::from_raw_parts(self.ptr, self.len, self.cap));
        }
    }

    /// Copies a C++-owned `Point2DArray` into a Rust `Vec<Point2D>` and frees the C++ buffer.
    ///
    /// - `array`: Descriptor returned by a `cpp_*` function (freed via `cpp_free_point2d_array`).
    /// - `status`: Status reported alongside `array`.
    ///
    /// # Safety
    /// `array` must be empty or a valid C++-allocated descriptor freeable with `cpp_free_point2d_array`.
    ///
    /// Example: `let points = unsafe { Point2DArray::take_cpp_owned(raw, status)? };`
    pub unsafe fn take_cpp_owned(array: Self, status: FfiStatus) -> Result<Vec<Point2D>, FfiStatus> {
        if status != FfiStatus::Ok {
            if !array.ptr.is_null() {
                // SAFETY: Release C++-allocated buffer before returning error.
                unsafe { cpp_free_point2d_array(array) };
            }
            return Err(status);
        }

        // Copy into Rust memory before freeing so Rust and C++ allocators never mix.
        // SAFETY: `array.ptr` is valid for `array.len` elements until freed below.
        let owned = unsafe { borrow_slice(array.ptr, array.len) }.map(|slice| slice.to_vec());

        // SAFETY: `array` was allocated by C++ and has not been freed yet.
        unsafe { cpp_free_point2d_array(array) };
        owned
    }
}
