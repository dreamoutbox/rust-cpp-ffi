use std::ffi::{c_char, c_void};

use crate::ffi::ffi_status::FfiStatus;
use crate::ffi::point2d::Point2D;

/// Opaque marker type matching `struct CppCounterHandle` in `cpp/include/cpp_counter.h`.
#[repr(C)]
pub struct CppCounterHandle {
    _private: [u8; 0],
}

/// C ABI callback signature matching `CppProgressCallback` in `cpp/include/cpp_ffi.h`.
pub type CppProgressCallback =
    Option<unsafe extern "C" fn(tag: *const c_char, score: i64, user_data: *mut c_void)>;

unsafe extern "C" {
    pub fn cpp_add(left: i32, right: i32) -> i32;

    pub fn cpp_format_greeting(name: *const c_char, out_status: *mut FfiStatus) -> *mut c_char;

    pub fn cpp_free_string(text: *mut c_char);

    pub fn cpp_compute_and_callback(
        origin: Point2D,
        target: Point2D,
        callback: CppProgressCallback,
        user_data: *mut c_void,
        out_distance: *mut f64,
    ) -> FfiStatus;

    pub fn cpp_orchestrate_rust_pipeline(
        factor_a: i32,
        factor_b: i32,
        bonus: i64,
        out_result: *mut i64,
    ) -> FfiStatus;

    pub fn cpp_counter_new(
        label: *const c_char,
        initial_value: i64,
        out_status: *mut FfiStatus,
    ) -> *mut CppCounterHandle;

    pub fn cpp_counter_add(
        handle: *mut CppCounterHandle,
        delta: i64,
        out_value: *mut i64,
    ) -> FfiStatus;

    pub fn cpp_counter_value(
        handle: *const CppCounterHandle,
        out_value: *mut i64,
    ) -> FfiStatus;

    pub fn cpp_counter_summary(
        handle: *const CppCounterHandle,
        out_status: *mut FfiStatus,
    ) -> *mut c_char;

    pub fn cpp_counter_destroy(handle: *mut CppCounterHandle);
}
