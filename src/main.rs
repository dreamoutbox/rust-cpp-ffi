use rust_cpp_ffi::{
    CppCounter, FfiStatus, Point2D, add_in_cpp, compute_distance_with_callback,
    format_greeting_via_cpp, orchestrate_rust_pipeline_via_cpp, rust_event_count,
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

    Ok(())
}

fn main() {
    if let Err(status) = run_demo() {
        eprintln!("FFI demo failed: {status}");
        std::process::exit(1);
    }
}
