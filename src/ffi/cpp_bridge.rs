use std::ffi::{c_char, c_void};

use crate::ffi::c_string_helper::{borrow_c_str, take_cpp_string, to_c_string};
use crate::ffi::cpp_bindings::{
    cpp_add, cpp_compute_and_callback, cpp_format_greeting, cpp_orchestrate_rust_pipeline,
};
use crate::ffi::ffi_status::FfiStatus;
use crate::ffi::point2d::Point2D;

/// Adds two 32-bit integers via C++ `cpp_add`.
///
/// - `left`: First summand.
/// - `right`: Second summand.
///
/// Example: `assert_eq!(add_in_cpp(20, 22), 42);`
pub fn add_in_cpp(left: i32, right: i32) -> i32 {
    // SAFETY: `cpp_add` is a pure scalar C ABI function.
    unsafe { cpp_add(left, right) }
}

/// Calls C++ `cpp_format_greeting`, which calls back into Rust to reverse `name`.
///
/// - `name`: UTF-8 name without interior NUL bytes.
///
/// Example: `let msg = format_greeting_via_cpp("Rust")?;`
pub fn format_greeting_via_cpp(name: &str) -> Result<String, FfiStatus> {
    let c_name = to_c_string(name)?;
    let mut status = FfiStatus::Ok;

    // SAFETY: `c_name` is null-terminated and `status` is valid for writes.
    let raw = unsafe { cpp_format_greeting(c_name.as_ptr(), &mut status) };
    // SAFETY: `raw` is owned by C++ and freed with `cpp_free_string`.
    unsafe { take_cpp_string(raw, status) }
}

/// Calls C++ to measure distance after Rust transforms `origin`, invoking `on_progress` on C++'s callback.
///
/// - `origin`: Starting point (transformed in Rust via `rust_transform_point`).
/// - `target`: Destination point.
/// - `on_progress`: Rust closure invoked synchronously by C++ with `(tag, rounded_distance)`.
///
/// Example:
/// `let dist = compute_distance_with_callback(a, b, |tag, score| println!("{tag}: {score}"))?;`
pub fn compute_distance_with_callback<F>(
    origin: Point2D,
    target: Point2D,
    mut on_progress: F,
) -> Result<f64, FfiStatus>
where
    F: FnMut(&str, i64),
{
    /// Trampoline bridging C's `(const char*, int64_t, void*)` callback into a typed Rust closure.
    unsafe extern "C" fn trampoline<F: FnMut(&str, i64)>(
        tag: *const c_char,
        score: i64,
        user_data: *mut c_void,
    ) {
        if user_data.is_null() {
            return;
        }
        // SAFETY: `user_data` points to `on_progress` on the caller's stack for the duration of the call.
        let callback = unsafe { &mut *(user_data as *mut F) };
        // SAFETY: `tag` is borrowed from C++ for the duration of this synchronous callback.
        let label = unsafe { borrow_c_str(tag) }.unwrap_or("<invalid-utf8>");
        callback(label, score);
    }

    let mut distance = 0.0_f64;
    let user_data = (&mut on_progress as *mut F).cast::<c_void>();

    // SAFETY: `user_data` remains valid until `cpp_compute_and_callback` returns synchronously.
    let status = unsafe {
        cpp_compute_and_callback(
            origin,
            target,
            Some(trampoline::<F>),
            user_data,
            &mut distance,
        )
    };
    status.into_result()?;
    Ok(distance)
}

/// Calls C++ `cpp_orchestrate_rust_pipeline`, which drives Rust multiplication,
/// Rust's opaque `RustAccumulator`, and Rust's event hook.
///
/// - `factor_a`: First multiplier passed to Rust from C++.
/// - `factor_b`: Second multiplier passed to Rust from C++.
/// - `bonus`: Added via Rust's opaque accumulator.
///
/// Example: `assert_eq!(orchestrate_rust_pipeline_via_cpp(6, 7, 10)?, 52);`
pub fn orchestrate_rust_pipeline_via_cpp(
    factor_a: i32,
    factor_b: i32,
    bonus: i64,
) -> Result<i64, FfiStatus> {
    let mut result = 0_i64;
    // SAFETY: `result` is valid for writes.
    let status = unsafe { cpp_orchestrate_rust_pipeline(factor_a, factor_b, bonus, &mut result) };
    status.into_result()?;
    Ok(result)
}
