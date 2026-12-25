use std::ffi::c_char;

use crate::ffi::ffi_status::FfiStatus;
use crate::ffi::point2d::Point2D;
use crate::ffi::point2d_array::Point2DArray;
use crate::ffi::str_slice::StrSlice;

unsafe extern "C" {
    pub fn cpp_sum_f64(items: *const f64, len: usize, out_sum: *mut f64) -> FfiStatus;

    pub fn cpp_join_strings(
        items: *const StrSlice,
        len: usize,
        separator: StrSlice,
        out_status: *mut FfiStatus,
    ) -> *mut c_char;

    pub fn cpp_translate_points(
        items: *const Point2D,
        len: usize,
        offset: Point2D,
        out_status: *mut FfiStatus,
    ) -> Point2DArray;

    pub fn cpp_free_point2d_array(array: Point2DArray);
}
