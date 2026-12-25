use std::ptr;
use std::slice;

use rust_cpp_ffi::{
    FfiStatus, Point2D, Point2DArray, StrSlice, join_strings_in_cpp, rust_count_matching_prefix,
    rust_free_point2d_array, rust_scale_f64_in_place, rust_transform_points, sum_f64_in_cpp,
    translate_points_in_cpp,
};

#[test]
fn rust_calls_cpp_primitive_f64_array() {
    let total = sum_f64_in_cpp(&[1.5, 2.5, 6.0]).expect("sum should succeed");
    assert!((total - 10.0).abs() < 1e-9);

    let empty_total = sum_f64_in_cpp(&[]).expect("empty sum should succeed");
    assert!((empty_total - 0.0).abs() < 1e-9);
}

#[test]
fn rust_calls_cpp_string_slice_array() {
    let joined = join_strings_in_cpp(&["alpha", "beta", "gamma"], ", ").expect("join should work");
    assert_eq!(joined, "alpha, beta, gamma");

    let empty_joined = join_strings_in_cpp(&[], ", ").expect("empty join should work");
    assert_eq!(empty_joined, "");

    let unicode = join_strings_in_cpp(&["café", "naïve"], " / ").expect("utf-8 join should work");
    assert_eq!(unicode, "café / naïve");
}

#[test]
fn rust_calls_cpp_point2d_struct_array() {
    let input = [Point2D::new(1.0, 2.0), Point2D::new(-3.0, 4.5)];
    let offset = Point2D::new(10.0, -2.0);

    let translated = translate_points_in_cpp(&input, offset).expect("translate should succeed");
    assert_eq!(
        translated,
        vec![Point2D::new(11.0, 0.0), Point2D::new(7.0, 2.5)]
    );

    let empty = translate_points_in_cpp(&[], offset).expect("empty translate should succeed");
    assert!(empty.is_empty());
}

#[test]
fn cpp_calls_rust_mutable_f64_array_and_guards() {
    let mut values = [1.5_f64, -2.0, 4.0];
    // SAFETY: `values` is valid and exclusively owned for the call.
    let status = unsafe { rust_scale_f64_in_place(values.as_mut_ptr(), values.len(), 2.0) };
    assert_eq!(status, FfiStatus::Ok);
    assert_eq!(values, [3.0, -4.0, 8.0]);

    // Empty slice with null pointer must succeed without invoking UB in `from_raw_parts_mut`.
    // SAFETY: `len == 0` short-circuits before dereferencing `ptr`.
    assert_eq!(
        unsafe { rust_scale_f64_in_place(ptr::null_mut(), 0, 5.0) },
        FfiStatus::Ok
    );

    // Non-empty slice with null pointer must report `NullPointer`.
    // SAFETY: Null pointer is rejected by `borrow_slice_mut`.
    assert_eq!(
        unsafe { rust_scale_f64_in_place(ptr::null_mut(), 3, 5.0) },
        FfiStatus::NullPointer
    );
}

#[test]
fn cpp_calls_rust_string_slice_array_and_validates_utf8() {
    let items = [
        StrSlice::from_utf8("ffi_add"),
        StrSlice::from_utf8("core_init"),
        StrSlice::from_utf8("ffi_join"),
    ];
    let prefix = StrSlice::from_utf8("ffi_");
    let mut count = 0_usize;

    // SAFETY: All slices borrow stack string literals alive for the duration of the call.
    let status =
        unsafe { rust_count_matching_prefix(items.as_ptr(), items.len(), prefix, &mut count) };
    assert_eq!(status, FfiStatus::Ok);
    assert_eq!(count, 2);

    // Empty slice with null pointer is valid and yields 0 matches.
    // SAFETY: `len == 0` short-circuits before dereferencing `items`.
    assert_eq!(
        unsafe { rust_count_matching_prefix(ptr::null(), 0, prefix, &mut count) },
        FfiStatus::Ok
    );
    assert_eq!(count, 0);

    // Invalid UTF-8 bytes must return `InvalidUtf8`.
    let bad_bytes = [0xFF_u8, 0xFE_u8];
    let bad_items = [StrSlice {
        ptr: bad_bytes.as_ptr(),
        len: bad_bytes.len(),
    }];
    // SAFETY: `bad_items` points to valid readable bytes that are invalid UTF-8.
    let utf8_status = unsafe {
        rust_count_matching_prefix(bad_items.as_ptr(), bad_items.len(), prefix, &mut count)
    };
    assert_eq!(utf8_status, FfiStatus::InvalidUtf8);
}

#[test]
fn cpp_calls_rust_point2d_struct_array_and_frees_result() {
    let input = [Point2D::new(1.0, 2.0), Point2D::new(3.0, 4.0)];
    let mut status = FfiStatus::Ok;

    // SAFETY: `input` is live for the call; returned `Point2DArray` is freed below.
    let owned = unsafe { rust_transform_points(input.as_ptr(), input.len(), &mut status) };
    assert_eq!(status, FfiStatus::Ok);
    assert_eq!(owned.len, 2);
    assert!(!owned.ptr.is_null());

    // SAFETY: `owned.ptr` is valid for `owned.len` points until `rust_free_point2d_array`.
    let result = unsafe { slice::from_raw_parts(owned.ptr, owned.len) }.to_vec();
    // SAFETY: `owned` was created by `rust_transform_points`.
    unsafe { rust_free_point2d_array(owned) };
    assert_eq!(result, vec![Point2D::new(3.0, 1.0), Point2D::new(5.0, 3.0)]);

    // Empty array returns null/empty descriptor and frees cleanly.
    // SAFETY: `len == 0` is safe even with null input.
    let empty = unsafe { rust_transform_points(ptr::null(), 0, &mut status) };
    assert_eq!(status, FfiStatus::Ok);
    assert_eq!(empty.len, 0);
    assert!(empty.ptr.is_null());
    // SAFETY: Empty descriptor is a safe no-op to free.
    unsafe { rust_free_point2d_array(empty) };
    // SAFETY: Explicit empty descriptor is also a safe no-op to free.
    unsafe { rust_free_point2d_array(Point2DArray::empty()) };

    // Non-empty with null input returns `NullPointer`.
    // SAFETY: Null pointer guard rejects `items == null` when `len > 0`.
    let failed = unsafe { rust_transform_points(ptr::null(), 2, &mut status) };
    assert_eq!(status, FfiStatus::NullPointer);
    assert!(failed.ptr.is_null());
}
