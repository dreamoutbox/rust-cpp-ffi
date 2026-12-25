/// Plain-old-data 2D point passed by value across the Rust <-> C++ C ABI boundary.
///
/// Field layout must match `Point2D` in `cpp/include/point2d.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    /// Creates a new 2D point from `x` and `y` coordinates.
    ///
    /// Example: `let point = Point2D::new(3.0, 4.0);`
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Reflects the point across `y = x` and shifts `x` by `+1.0`.
    ///
    /// Example: `Point2D::new(2.0, 5.0).transformed() == Point2D::new(6.0, 2.0)`
    pub const fn transformed(self) -> Self {
        Self {
            x: self.y + 1.0,
            y: self.x,
        }
    }
}
