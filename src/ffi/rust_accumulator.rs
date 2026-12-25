use crate::ffi::ffi_status::FfiStatus;

/// Opaque Rust state exposed to C++ through the C ABI in `cpp/include/rust_accumulator.h`.
pub struct RustAccumulator {
    total: i64,
}

impl RustAccumulator {
    /// Creates an accumulator initialized to `initial_total`.
    ///
    /// Example: `let mut acc = RustAccumulator::new(10);`
    pub fn new(initial_total: i64) -> Self {
        Self {
            total: initial_total,
        }
    }

    /// Adds `amount` with overflow checking and returns the updated total.
    ///
    /// - `amount`: Signed value to add.
    ///
    /// Example: `assert_eq!(acc.add(5), Ok(15));`
    pub fn add(&mut self, amount: i64) -> Result<i64, FfiStatus> {
        let updated = self
            .total
            .checked_add(amount)
            .ok_or(FfiStatus::InvalidArgument)?;
        self.total = updated;
        Ok(updated)
    }

    /// Returns the current accumulated total.
    pub fn total(&self) -> i64 {
        self.total
    }
}

/// Allocates a heap-owned `RustAccumulator` and transfers its raw pointer to C++.
///
/// - `initial_total`: Starting integer total.
///
/// Example (C++): `RustAccumulatorHandle* acc = rust_accumulator_new(10);`
#[unsafe(no_mangle)]
pub extern "C" fn rust_accumulator_new(initial_total: i64) -> *mut RustAccumulator {
    Box::into_raw(Box::new(RustAccumulator::new(initial_total)))
}

/// Adds `amount` to the Rust accumulator and optionally writes the updated total to `out_total`.
///
/// - `handle`: Non-null pointer returned by `rust_accumulator_new`.
/// - `amount`: Signed integer delta.
/// - `out_total`: Optional output pointer receiving the new total.
///
/// # Safety
/// `handle` must be null or a live pointer created by `rust_accumulator_new`.
/// `out_total` must be null or valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_accumulator_add(
    handle: *mut RustAccumulator,
    amount: i64,
    out_total: *mut i64,
) -> FfiStatus {
    // SAFETY: Null is handled immediately; non-null pointers are guaranteed live by the C ABI contract.
    let Some(accumulator) = (unsafe { handle.as_mut() }) else {
        return FfiStatus::NullPointer;
    };

    match accumulator.add(amount) {
        Ok(updated) => {
            if !out_total.is_null() {
                // SAFETY: Caller guarantees `out_total` is valid for writes when non-null.
                unsafe { *out_total = updated };
            }
            FfiStatus::Ok
        }
        Err(status) => status,
    }
}

/// Reads the current total of `handle` into `out_total`.
///
/// - `handle`: Non-null pointer returned by `rust_accumulator_new`.
/// - `out_total`: Non-null output pointer receiving the current total.
///
/// # Safety
/// `handle` must be null or a live pointer created by `rust_accumulator_new`.
/// `out_total` must be null or valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_accumulator_total(
    handle: *const RustAccumulator,
    out_total: *mut i64,
) -> FfiStatus {
    // SAFETY: Null is checked before dereferencing.
    let Some(accumulator) = (unsafe { handle.as_ref() }) else {
        return FfiStatus::NullPointer;
    };
    if out_total.is_null() {
        return FfiStatus::NullPointer;
    }

    // SAFETY: `out_total` is non-null and valid for writes.
    unsafe { *out_total = accumulator.total() };
    FfiStatus::Ok
}

/// Destroys a `RustAccumulator` previously returned by `rust_accumulator_new`. Safe on null.
///
/// - `handle`: Owned pointer to reclaim and drop.
///
/// # Safety
/// `handle` must be null or a live, unfreed pointer returned by `rust_accumulator_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_accumulator_destroy(handle: *mut RustAccumulator) {
    if handle.is_null() {
        return;
    }
    // SAFETY: `handle` came from `Box::into_raw` and is freed at most once.
    unsafe {
        drop(Box::from_raw(handle));
    }
}
