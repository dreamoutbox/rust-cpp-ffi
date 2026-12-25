use rust_cpp_ffi::{
    CppCounter, FfiStatus, Point2D, add_in_cpp, compute_distance_with_callback,
    format_greeting_via_cpp, join_strings_in_cpp, orchestrate_rust_pipeline_via_cpp,
    rust_event_count, sum_f64_in_cpp, translate_points_in_cpp,
};

fn run_demo() -> Result<(), FfiStatus> {
    println!("=== Rust Host Calling C++ (and Rust -> C++ -> Rust) ===");

    // 1. Primitive call: Rust -> C++.
    let sum = add_in_cpp(20, 22);
    println!("1. add_in_cpp(20, 22) = {sum}");

    // 2. String round-trip: Rust -> C++ -> Rust (`rust_reverse_string`) -> C++ -> Rust.
    let greeting = format_greeting_via_cpp("Antigravity")?;
    println!("2. format_greeting_via_cpp(\"Antigravity\") = \"{greeting}\"");

    // 3. Shared POD struct + Rust callback invoked by C++ after calling `rust_transform_point`.
    let origin = Point2D::new(2.0, 5.0);
    let target = Point2D::new(9.0, 6.0);
    let distance = compute_distance_with_callback(origin, target, |tag, score| {
        println!("  [Rust closure callback] tag={tag}, rounded_distance={score}");
    })?;
    println!("3. compute_distance_with_callback({origin:?}, {target:?}) = {distance:.2}");

    // 4. Opaque C++ class lifecycle managed via Rust RAII (`Drop` calls `cpp_counter_destroy`).
    let mut counter = CppCounter::new("requests", 10)?;
    counter.add(5)?;
    counter.add(-2)?;
    println!(
        "4. CppCounter summary = \"{}\" (value={})",
        counter.summary()?,
        counter.value()?
    );

    // 5. C++ orchestrating Rust exports (`rust_multiply` + opaque `RustAccumulator` + event hook).
    let pipeline_result = orchestrate_rust_pipeline_via_cpp(6, 7, 10)?;
    println!(
        "5. orchestrate_rust_pipeline_via_cpp(6, 7, 10) = {pipeline_result} (rust_event_count={})",
        rust_event_count()
    );

    // 6. Borrowed primitive number array: Rust slice -> C++ sum.
    let values = [1.5, 2.5, 6.0];
    let sum_f64 = sum_f64_in_cpp(&values)?;
    println!("6. sum_f64_in_cpp({values:?}) = {sum_f64:.2}");

    // 7. Borrowed string slice array (zero-copy StrSlice): Rust -> C++ join.
    let words = ["rust", "calls", "cpp", "arrays"];
    let joined = join_strings_in_cpp(&words, " -> ")?;
    println!("7. join_strings_in_cpp({words:?}) = \"{joined}\"");

    // 8. Borrowed #[repr(C)] struct array -> C++ returns owned Point2DArray -> Rust Vec.
    let points = [Point2D::new(1.0, 2.0), Point2D::new(3.0, 4.0)];
    let translated = translate_points_in_cpp(&points, Point2D::new(10.0, -5.0))?;
    println!("8. translate_points_in_cpp({points:?}, (10, -5)) = {translated:?}");

    Ok(())
}

fn main() {
    if let Err(status) = run_demo() {
        eprintln!("FFI demo failed: {status}");
        std::process::exit(1);
    }
}
