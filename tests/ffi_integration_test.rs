use std::ffi::{CStr, CString};
use std::ptr;

use rust_cpp_ffi::{
    CppCounter, FfiStatus, Point2D, add_in_cpp, compute_distance_with_callback,
    format_greeting_via_cpp, orchestrate_rust_pipeline_via_cpp, rust_accumulator_add,
    rust_accumulator_destroy, rust_accumulator_new, rust_accumulator_total, rust_event_count,
    rust_free_string, rust_multiply, rust_reverse_string, rust_transform_point,
};

#[test]
fn rust_calls_cpp_primitives() {
    assert_eq!(add_in_cpp(20, 22), 42);
    assert_eq!(add_in_cpp(-10, 4), -6);
}

#[test]
fn rust_cpp_rust_string_round_trip() {
    let greeting = format_greeting_via_cpp("Rust").expect("greeting should succeed");
    assert_eq!(greeting, "Hello from C++, Rust (reversed by Rust: tsuR)");
}

#[test]
fn rust_calls_cpp_rejects_interior_nul_string() {
    let err = format_greeting_via_cpp("bad\0input").unwrap_err();
    assert_eq!(err, FfiStatus::InvalidArgument);
}

#[test]
fn rust_cpp_rust_point_and_callback() {
    let before = rust_event_count();
    let origin = Point2D::new(2.0, 5.0);
    // rust_transform_point({2, 5}) -> {6, 2}; distance to {9, 6} is hypot(3, 4) = 5.0.
    let target = Point2D::new(9.0, 6.0);

    let mut observed_tag = String::new();
    let mut observed_score = 0_i64;

    let distance = compute_distance_with_callback(origin, target, |tag, score| {
        observed_tag = tag.to_string();
        observed_score = score;
    })
    .expect("distance computation should succeed");

    assert!((distance - 5.0).abs() < 1e-9);
    assert_eq!(observed_tag, "distance_computed");
    assert_eq!(observed_score, 5);
    assert!(rust_event_count() > before);
}

#[test]
fn cpp_counter_lifecycle_and_error_handling() {
    let mut counter = CppCounter::new("jobs", 10).expect("counter creation should succeed");
    assert_eq!(counter.value(), Ok(10));
    assert_eq!(counter.add(5), Ok(15));
    assert_eq!(counter.add(-3), Ok(12));
    assert_eq!(counter.summary().as_deref(), Ok("jobs: 12"));

    // Overflow in C++ is caught at the FFI boundary and converted into an FfiStatus error.
    assert_eq!(counter.add(i64::MAX), Err(FfiStatus::InvalidArgument));
    assert_eq!(counter.value(), Ok(12));

    // Empty label triggers C++ `std::invalid_argument`, converted to `FfiStatus::InvalidArgument`.
    assert!(matches!(
        CppCounter::new("", 0),
        Err(FfiStatus::InvalidArgument)
    ));
}

#[test]
fn cpp_orchestrates_rust_exports_and_accumulator() {
    let before = rust_event_count();
    let total = orchestrate_rust_pipeline_via_cpp(6, 7, 10).expect("pipeline should succeed");
    assert_eq!(total, 52);
    assert!(rust_event_count() > before);

    // Overflow inside Rust's accumulator propagates back through C++ as `InvalidArgument`.
    let err = orchestrate_rust_pipeline_via_cpp(1, 1, i64::MAX).unwrap_err();
    assert_eq!(err, FfiStatus::InvalidArgument);
}

#[test]
fn rust_exports_handle_null_and_valid_c_abi_calls() {
    assert_eq!(rust_multiply(6, 7), 42);
    assert_eq!(
        rust_transform_point(Point2D::new(2.0, 5.0)),
        Point2D::new(6.0, 2.0)
    );

    let mut status = FfiStatus::Ok;
    // SAFETY: Passing null explicitly verifies null-pointer guard.
    let null_result = unsafe { rust_reverse_string(ptr::null(), &mut status) };
    assert!(null_result.is_null());
    assert_eq!(status, FfiStatus::NullPointer);

    let input = CString::new("hello").expect("static literal has no interior NUL");
    // SAFETY: `input` is a valid C string and returned pointer is freed with `rust_free_string`.
    let reversed_ptr = unsafe { rust_reverse_string(input.as_ptr(), &mut status) };
    assert_eq!(status, FfiStatus::Ok);
    assert!(!reversed_ptr.is_null());

    // SAFETY: `reversed_ptr` is non-null and null-terminated until freed below.
    let reversed = unsafe { CStr::from_ptr(reversed_ptr) }
        .to_str()
        .expect("reversed UTF-8 should be valid")
        .to_owned();
    // SAFETY: `reversed_ptr` was allocated by `rust_reverse_string`.
    unsafe { rust_free_string(reversed_ptr) };
    assert_eq!(reversed, "olleh");

    let handle = rust_accumulator_new(5);
    let mut total = 0_i64;
    // SAFETY: `handle` is live until `rust_accumulator_destroy`.
    unsafe {
        assert_eq!(rust_accumulator_add(handle, 7, &mut total), FfiStatus::Ok);
        assert_eq!(total, 12);
        assert_eq!(
            rust_accumulator_total(handle, &mut total),
            FfiStatus::Ok
        );
        assert_eq!(total, 12);
        assert_eq!(
            rust_accumulator_add(ptr::null_mut(), 1, &mut total),
            FfiStatus::NullPointer
        );
        rust_accumulator_destroy(handle);
        rust_accumulator_destroy(ptr::null_mut());
    }
}
