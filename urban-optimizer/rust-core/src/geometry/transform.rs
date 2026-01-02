//! Geometric Transformations
//!
//! 2D transformation matrices and operations.

use super::{Point2D, Polygon};
use serde::{Deserialize, Serialize};

/// 2D Affine transformation matrix
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Transform2D {
    // 3x3 matrix stored as [a, b, c, d, e, f]
    // | a b e |
    // | c d f |
    // | 0 0 1 |
    pub a: f64, // scale x / rotate
    pub b: f64, // shear x
    pub c: f64, // shear y
    pub d: f64, // scale y / rotate
    pub e: f64, // translate x
    pub f: f64, // translate y
}

impl Transform2D {
    /// Identity transform
    pub fn identity() -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: 0.0,
            f: 0.0,
        }
    }

    /// Translation transform
    pub fn translate(dx: f64, dy: f64) -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: dx,
            f: dy,
        }
    }

    /// Uniform scale transform
    pub fn scale(factor: f64) -> Self {
        Self::scale_xy(factor, factor)
    }

    /// Non-uniform scale transform
    pub fn scale_xy(sx: f64, sy: f64) -> Self {
        Self {
            a: sx,
            b: 0.0,
            c: 0.0,
            d: sy,
            e: 0.0,
            f: 0.0,
        }
    }

    /// Rotation transform (angle in radians)
    pub fn rotate(angle: f64) -> Self {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Self {
            a: cos_a,
            b: -sin_a,
            c: sin_a,
            d: cos_a,
            e: 0.0,
            f: 0.0,
        }
    }

    /// Rotation around a point
    pub fn rotate_around(angle: f64, center: &Point2D) -> Self {
        Self::translate(center.x, center.y)
            .then(&Self::rotate(angle))
            .then(&Self::translate(-center.x, -center.y))
    }

    /// Mirror across X axis
    pub fn mirror_x() -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: -1.0,
            e: 0.0,
            f: 0.0,
        }
    }

    /// Mirror across Y axis
    pub fn mirror_y() -> Self {
        Self {
            a: -1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: 0.0,
            f: 0.0,
        }
    }

    /// Compose with another transform (this * other)
    pub fn then(&self, other: &Transform2D) -> Transform2D {
        Transform2D {
            a: self.a * other.a + self.b * other.c,
            b: self.a * other.b + self.b * other.d,
            c: self.c * other.a + self.d * other.c,
            d: self.c * other.b + self.d * other.d,
            e: self.a * other.e + self.b * other.f + self.e,
            f: self.c * other.e + self.d * other.f + self.f,
        }
    }

    /// Apply transform to a point
    pub fn apply(&self, point: &Point2D) -> Point2D {
        Point2D {
            x: self.a * point.x + self.b * point.y + self.e,
            y: self.c * point.x + self.d * point.y + self.f,
        }
    }

    /// Apply transform to a polygon
    pub fn apply_to_polygon(&self, polygon: &Polygon) -> Polygon {
        let vertices: Vec<Point2D> = polygon.vertices().iter().map(|v| self.apply(v)).collect();
        Polygon::new(vertices)
    }

    /// Calculate determinant
    pub fn determinant(&self) -> f64 {
        self.a * self.d - self.b * self.c
    }

    /// Calculate inverse transform (if exists)
    pub fn inverse(&self) -> Option<Transform2D> {
        let det = self.determinant();
        if det.abs() < 1e-10 {
            return None;
        }

        let inv_det = 1.0 / det;

        Some(Transform2D {
            a: self.d * inv_det,
            b: -self.b * inv_det,
            c: -self.c * inv_det,
            d: self.a * inv_det,
            e: (self.b * self.f - self.d * self.e) * inv_det,
            f: (self.c * self.e - self.a * self.f) * inv_det,
        })
    }

    /// Check if transform is identity
    pub fn is_identity(&self) -> bool {
        (self.a - 1.0).abs() < 1e-10
            && self.b.abs() < 1e-10
            && self.c.abs() < 1e-10
            && (self.d - 1.0).abs() < 1e-10
            && self.e.abs() < 1e-10
            && self.f.abs() < 1e-10
    }

    /// Extract rotation angle (in radians)
    pub fn rotation(&self) -> f64 {
        self.c.atan2(self.a)
    }

    /// Extract translation
    pub fn translation(&self) -> (f64, f64) {
        (self.e, self.f)
    }

    /// Extract scale factors
    pub fn scale_factors(&self) -> (f64, f64) {
        let sx = (self.a * self.a + self.c * self.c).sqrt();
        let sy = (self.b * self.b + self.d * self.d).sqrt();
        (sx, sy)
    }
}

impl Default for Transform2D {
    fn default() -> Self {
        Self::identity()
    }
}

/// Builder for complex transforms
pub struct TransformBuilder {
    transform: Transform2D,
}

impl TransformBuilder {
    pub fn new() -> Self {
        Self {
            transform: Transform2D::identity(),
        }
    }

    pub fn translate(mut self, dx: f64, dy: f64) -> Self {
        self.transform = self.transform.then(&Transform2D::translate(dx, dy));
        self
    }

    pub fn rotate(mut self, angle: f64) -> Self {
        self.transform = self.transform.then(&Transform2D::rotate(angle));
        self
    }

    pub fn rotate_around(mut self, angle: f64, center: &Point2D) -> Self {
        self.transform = self.transform.then(&Transform2D::rotate_around(angle, center));
        self
    }

    pub fn scale(mut self, factor: f64) -> Self {
        self.transform = self.transform.then(&Transform2D::scale(factor));
        self
    }

    pub fn scale_xy(mut self, sx: f64, sy: f64) -> Self {
        self.transform = self.transform.then(&Transform2D::scale_xy(sx, sy));
        self
    }

    pub fn mirror_x(mut self) -> Self {
        self.transform = self.transform.then(&Transform2D::mirror_x());
        self
    }

    pub fn mirror_y(mut self) -> Self {
        self.transform = self.transform.then(&Transform2D::mirror_y());
        self
    }

    pub fn build(self) -> Transform2D {
        self.transform
    }
}

impl Default for TransformBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn test_identity() {
        let t = Transform2D::identity();
        let p = Point2D::new(5.0, 10.0);
        let result = t.apply(&p);
        assert!((result.x - 5.0).abs() < 1e-10);
        assert!((result.y - 10.0).abs() < 1e-10);
    }

    #[test]
    fn test_translation() {
        let t = Transform2D::translate(10.0, 20.0);
        let p = Point2D::new(5.0, 5.0);
        let result = t.apply(&p);
        assert!((result.x - 15.0).abs() < 1e-10);
        assert!((result.y - 25.0).abs() < 1e-10);
    }

    #[test]
    fn test_rotation() {
        let t = Transform2D::rotate(PI / 2.0);
        let p = Point2D::new(1.0, 0.0);
        let result = t.apply(&p);
        assert!(result.x.abs() < 1e-10);
        assert!((result.y - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_scale() {
        let t = Transform2D::scale(2.0);
        let p = Point2D::new(5.0, 10.0);
        let result = t.apply(&p);
        assert!((result.x - 10.0).abs() < 1e-10);
        assert!((result.y - 20.0).abs() < 1e-10);
    }

    #[test]
    fn test_inverse() {
        let t = Transform2D::translate(10.0, 20.0)
            .then(&Transform2D::rotate(PI / 4.0))
            .then(&Transform2D::scale(2.0));

        let inv = t.inverse().unwrap();
        let composed = t.then(&inv);

        assert!(composed.is_identity() || {
            // Check individual components
            (composed.a - 1.0).abs() < 1e-6
                && composed.b.abs() < 1e-6
                && composed.c.abs() < 1e-6
                && (composed.d - 1.0).abs() < 1e-6
                && composed.e.abs() < 1e-6
                && composed.f.abs() < 1e-6
        });
    }

    #[test]
    fn test_builder() {
        let center = Point2D::new(5.0, 5.0);
        let t = TransformBuilder::new()
            .translate(10.0, 0.0)
            .rotate_around(PI / 2.0, &center)
            .scale(2.0)
            .build();

        assert!(!t.is_identity());
    }
}
