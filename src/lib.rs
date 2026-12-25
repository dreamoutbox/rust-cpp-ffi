pub mod ffi;

pub use ffi::cpp_bridge::{
    add_in_cpp, compute_distance_with_callback, format_greeting_via_cpp,
    orchestrate_rust_pipeline_via_cpp,
};
pub use ffi::cpp_counter::CppCounter;
pub use ffi::ffi_status::FfiStatus;
pub use ffi::point2d::Point2D;
pub use ffi::rust_accumulator::{
    RustAccumulator, rust_accumulator_add, rust_accumulator_destroy, rust_accumulator_new,
    rust_accumulator_total,
};
pub use ffi::rust_exports::{
    rust_event_count, rust_free_string, rust_multiply, rust_on_cpp_event, rust_reverse_string,
    rust_transform_point,
};
