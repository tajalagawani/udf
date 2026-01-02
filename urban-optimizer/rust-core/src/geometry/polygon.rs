//! Polygon Operations
//!
//! Core polygon type and operations for parcel/building geometry.

use super::Point2D;
use serde::{Deserialize, Serialize};

/// A 2D polygon defined by vertices
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Polygon {
    /// Vertices in counter-clockwise order
    vertices: Vec<Point2D>,
}

impl Polygon {
    /// Create a new polygon from vertices
    pub fn new(vertices: Vec<Point2D>) -> Self {
        Self { vertices }
    }

    /// Create from array of coordinate pairs
    pub fn from_coords(coords: &[[f64; 2]]) -> Self {
        let vertices = coords.iter().map(|c| Point2D::from_array(*c)).collect();
        Self { vertices }
    }

    /// Get vertices
    pub fn vertices(&self) -> &[Point2D] {
        &self.vertices
    }

    /// Get number of vertices
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    /// Calculate area using the shoelace formula
    pub fn area(&self) -> f64 {
        let n = self.vertices.len();
        if n < 3 {
            return 0.0;
        }

        let mut area = 0.0;
        for i in 0..n {
            let j = (i + 1) % n;
            area += self.vertices[i].x * self.vertices[j].y;
            area -= self.vertices[j].x * self.vertices[i].y;
        }

        (area / 2.0).abs()
    }

    /// Calculate perimeter
    pub fn perimeter(&self) -> f64 {
        let n = self.vertices.len();
        if n < 2 {
            return 0.0;
        }

        let mut perimeter = 0.0;
        for i in 0..n {
            let j = (i + 1) % n;
            perimeter += self.vertices[i].distance_to(&self.vertices[j]);
        }

        perimeter
    }

    /// Calculate centroid
    pub fn centroid(&self) -> Point2D {
        let n = self.vertices.len();
        if n == 0 {
            return Point2D::origin();
        }

        let mut cx = 0.0;
        let mut cy = 0.0;
        let mut signed_area = 0.0;

        for i in 0..n {
            let j = (i + 1) % n;
            let cross = self.vertices[i].x * self.vertices[j].y
                - self.vertices[j].x * self.vertices[i].y;
            signed_area += cross;
            cx += (self.vertices[i].x + self.vertices[j].x) * cross;
            cy += (self.vertices[i].y + self.vertices[j].y) * cross;
        }

        signed_area *= 0.5;
        if signed_area.abs() < 1e-10 {
            // Degenerate polygon - return average of vertices
            let sum_x: f64 = self.vertices.iter().map(|v| v.x).sum();
            let sum_y: f64 = self.vertices.iter().map(|v| v.y).sum();
            return Point2D::new(sum_x / n as f64, sum_y / n as f64);
        }

        cx /= 6.0 * signed_area;
        cy /= 6.0 * signed_area;

        Point2D::new(cx, cy)
    }

    /// Get bounding box as (min_x, min_y, max_x, max_y)
    pub fn bounding_box(&self) -> (f64, f64, f64, f64) {
        if self.vertices.is_empty() {
            return (0.0, 0.0, 0.0, 0.0);
        }

        let mut min_x = f64::MAX;
        let mut min_y = f64::MAX;
        let mut max_x = f64::MIN;
        let mut max_y = f64::MIN;

        for v in &self.vertices {
            min_x = min_x.min(v.x);
            min_y = min_y.min(v.y);
            max_x = max_x.max(v.x);
            max_y = max_y.max(v.y);
        }

        (min_x, min_y, max_x, max_y)
    }

    /// Get bounding box dimensions
    pub fn bounding_box_size(&self) -> (f64, f64) {
        let (min_x, min_y, max_x, max_y) = self.bounding_box();
        (max_x - min_x, max_y - min_y)
    }

    /// Check if a point is inside the polygon (ray casting)
    pub fn contains_point(&self, point: &Point2D) -> bool {
        let n = self.vertices.len();
        if n < 3 {
            return false;
        }

        let mut inside = false;
        let mut j = n - 1;

        for i in 0..n {
            let vi = &self.vertices[i];
            let vj = &self.vertices[j];

            if ((vi.y > point.y) != (vj.y > point.y))
                && (point.x < (vj.x - vi.x) * (point.y - vi.y) / (vj.y - vi.y) + vi.x)
            {
                inside = !inside;
            }
            j = i;
        }

        inside
    }

    /// Get edges as list of (start, end) point pairs
    pub fn edges(&self) -> Vec<(Point2D, Point2D)> {
        let n = self.vertices.len();
        let mut edges = Vec::with_capacity(n);

        for i in 0..n {
            let j = (i + 1) % n;
            edges.push((self.vertices[i], self.vertices[j]));
        }

        edges
    }

    /// Get edge at index
    pub fn edge(&self, index: usize) -> Option<(Point2D, Point2D)> {
        let n = self.vertices.len();
        if index >= n {
            return None;
        }
        let j = (index + 1) % n;
        Some((self.vertices[index], self.vertices[j]))
    }

    /// Get edge lengths
    pub fn edge_lengths(&self) -> Vec<f64> {
        self.edges()
            .iter()
            .map(|(a, b)| a.distance_to(b))
            .collect()
    }

    /// Get edge angles (in radians, from positive x-axis)
    pub fn edge_angles(&self) -> Vec<f64> {
        self.edges()
            .iter()
            .map(|(a, b)| (b.y - a.y).atan2(b.x - a.x))
            .collect()
    }

    /// Apply setbacks to create a smaller interior polygon
    pub fn apply_setbacks(&self, setback: f64) -> Polygon {
        self.offset(-setback)
    }

    /// Apply different setbacks per edge
    pub fn apply_setbacks_per_edge(&self, setbacks: &[f64]) -> Polygon {
        let n = self.vertices.len();
        if setbacks.len() != n {
            return self.clone();
        }

        // Calculate offset edges
        let mut offset_edges: Vec<(Point2D, Point2D)> = Vec::with_capacity(n);

        for i in 0..n {
            let j = (i + 1) % n;
            let edge_start = self.vertices[i];
            let edge_end = self.vertices[j];

            // Calculate edge normal (inward)
            let dx = edge_end.x - edge_start.x;
            let dy = edge_end.y - edge_start.y;
            let len = (dx * dx + dy * dy).sqrt();

            if len < 1e-10 {
                continue;
            }

            // Normal pointing inward (right-hand rule for CCW polygon)
            let nx = dy / len;
            let ny = -dx / len;

            // Offset the edge
            let setback = setbacks[i];
            let offset_start = Point2D::new(
                edge_start.x + nx * setback,
                edge_start.y + ny * setback,
            );
            let offset_end = Point2D::new(
                edge_end.x + nx * setback,
                edge_end.y + ny * setback,
            );

            offset_edges.push((offset_start, offset_end));
        }

        // Intersect adjacent edges to get new vertices
        let mut new_vertices = Vec::with_capacity(n);

        for i in 0..offset_edges.len() {
            let j = (i + 1) % offset_edges.len();

            if let Some(intersection) = line_intersection(
                &offset_edges[i].0,
                &offset_edges[i].1,
                &offset_edges[j].0,
                &offset_edges[j].1,
            ) {
                new_vertices.push(intersection);
            }
        }

        if new_vertices.len() < 3 {
            // Setbacks too large - return empty polygon
            return Polygon::new(vec![]);
        }

        Polygon::new(new_vertices)
    }

    /// Offset polygon by distance (positive = outward, negative = inward)
    pub fn offset(&self, distance: f64) -> Polygon {
        let n = self.vertices.len();
        if n < 3 {
            return self.clone();
        }

        // Calculate offset edges
        let mut offset_edges: Vec<(Point2D, Point2D)> = Vec::with_capacity(n);

        for i in 0..n {
            let j = (i + 1) % n;
            let edge_start = self.vertices[i];
            let edge_end = self.vertices[j];

            let dx = edge_end.x - edge_start.x;
            let dy = edge_end.y - edge_start.y;
            let len = (dx * dx + dy * dy).sqrt();

            if len < 1e-10 {
                continue;
            }

            // Normal (for CCW polygon, inward is right-hand)
            let nx = dy / len;
            let ny = -dx / len;

            // For offset, we move perpendicular to edge
            let offset_start = Point2D::new(
                edge_start.x - nx * distance,
                edge_start.y - ny * distance,
            );
            let offset_end = Point2D::new(
                edge_end.x - nx * distance,
                edge_end.y - ny * distance,
            );

            offset_edges.push((offset_start, offset_end));
        }

        // Intersect adjacent edges
        let mut new_vertices = Vec::with_capacity(n);

        for i in 0..offset_edges.len() {
            let j = (i + 1) % offset_edges.len();

            if let Some(intersection) = line_intersection(
                &offset_edges[i].0,
                &offset_edges[i].1,
                &offset_edges[j].0,
                &offset_edges[j].1,
            ) {
                new_vertices.push(intersection);
            }
        }

        if new_vertices.len() < 3 {
            return Polygon::new(vec![]);
        }

        Polygon::new(new_vertices)
    }

    /// Translate polygon
    pub fn translate(&self, dx: f64, dy: f64) -> Polygon {
        let vertices = self.vertices.iter().map(|v| v.translate(dx, dy)).collect();
        Polygon::new(vertices)
    }

    /// Rotate polygon around its centroid
    pub fn rotate(&self, angle: f64) -> Polygon {
        let center = self.centroid();
        self.rotate_around(&center, angle)
    }

    /// Rotate polygon around a point
    pub fn rotate_around(&self, center: &Point2D, angle: f64) -> Polygon {
        let vertices = self
            .vertices
            .iter()
            .map(|v| v.rotate_around(center, angle))
            .collect();
        Polygon::new(vertices)
    }

    /// Scale polygon relative to centroid
    pub fn scale(&self, factor: f64) -> Polygon {
        let center = self.centroid();
        let vertices = self
            .vertices
            .iter()
            .map(|v| v.scale_around(&center, factor))
            .collect();
        Polygon::new(vertices)
    }

    /// Mirror polygon across the x-axis through centroid
    pub fn mirror_x(&self) -> Polygon {
        let center = self.centroid();
        let vertices = self
            .vertices
            .iter()
            .map(|v| Point2D::new(v.x, 2.0 * center.y - v.y))
            .collect();
        Polygon::new(vertices)
    }

    /// Mirror polygon across the y-axis through centroid
    pub fn mirror_y(&self) -> Polygon {
        let center = self.centroid();
        let vertices = self
            .vertices
            .iter()
            .map(|v| Point2D::new(2.0 * center.x - v.x, v.y))
            .collect();
        Polygon::new(vertices)
    }

    /// Check if polygon is convex
    pub fn is_convex(&self) -> bool {
        let n = self.vertices.len();
        if n < 3 {
            return false;
        }

        let mut sign = 0;

        for i in 0..n {
            let o = &self.vertices[i];
            let a = &self.vertices[(i + 1) % n];
            let b = &self.vertices[(i + 2) % n];

            let cross = (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);

            if cross.abs() < 1e-10 {
                continue;
            }

            let current_sign = if cross > 0.0 { 1 } else { -1 };

            if sign == 0 {
                sign = current_sign;
            } else if sign != current_sign {
                return false;
            }
        }

        true
    }

    /// Ensure vertices are in counter-clockwise order
    pub fn ensure_ccw(&mut self) {
        if self.signed_area() < 0.0 {
            self.vertices.reverse();
        }
    }

    /// Calculate signed area (positive = CCW, negative = CW)
    fn signed_area(&self) -> f64 {
        let n = self.vertices.len();
        if n < 3 {
            return 0.0;
        }

        let mut area = 0.0;
        for i in 0..n {
            let j = (i + 1) % n;
            area += self.vertices[i].x * self.vertices[j].y;
            area -= self.vertices[j].x * self.vertices[i].y;
        }

        area / 2.0
    }

    /// Convert to GeoJSON-style coordinate array
    pub fn to_geojson_coords(&self) -> Vec<[f64; 2]> {
        let mut coords: Vec<[f64; 2]> = self.vertices.iter().map(|v| v.to_array()).collect();
        // Ensure closed
        if !coords.is_empty() && coords.first() != coords.last() {
            if let Some(first) = coords.first().cloned() {
                coords.push(first);
            }
        }
        coords
    }
}

/// Find intersection point of two lines (not segments)
fn line_intersection(
    p1: &Point2D,
    p2: &Point2D,
    p3: &Point2D,
    p4: &Point2D,
) -> Option<Point2D> {
    let x1 = p1.x;
    let y1 = p1.y;
    let x2 = p2.x;
    let y2 = p2.y;
    let x3 = p3.x;
    let y3 = p3.y;
    let x4 = p4.x;
    let y4 = p4.y;

    let denom = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);

    if denom.abs() < 1e-10 {
        // Lines are parallel
        return None;
    }

    let t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / denom;

    Some(Point2D::new(x1 + t * (x2 - x1), y1 + t * (y2 - y1)))
}

/// Create a rectangular polygon
pub fn rectangle(width: f64, height: f64) -> Polygon {
    Polygon::new(vec![
        Point2D::new(0.0, 0.0),
        Point2D::new(width, 0.0),
        Point2D::new(width, height),
        Point2D::new(0.0, height),
    ])
}

/// Create a rectangular polygon centered at origin
pub fn rectangle_centered(width: f64, height: f64) -> Polygon {
    let hw = width / 2.0;
    let hh = height / 2.0;
    Polygon::new(vec![
        Point2D::new(-hw, -hh),
        Point2D::new(hw, -hh),
        Point2D::new(hw, hh),
        Point2D::new(-hw, hh),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn test_rectangle_area() {
        let rect = rectangle(10.0, 5.0);
        assert!((rect.area() - 50.0).abs() < 1e-10);
    }

    #[test]
    fn test_rectangle_perimeter() {
        let rect = rectangle(10.0, 5.0);
        assert!((rect.perimeter() - 30.0).abs() < 1e-10);
    }

    #[test]
    fn test_centroid() {
        let rect = rectangle(10.0, 10.0);
        let center = rect.centroid();
        assert!((center.x - 5.0).abs() < 1e-10);
        assert!((center.y - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_contains_point() {
        let rect = rectangle(10.0, 10.0);
        assert!(rect.contains_point(&Point2D::new(5.0, 5.0)));
        assert!(!rect.contains_point(&Point2D::new(15.0, 5.0)));
    }

    #[test]
    fn test_setback() {
        let rect = rectangle(20.0, 10.0);
        let setback = rect.apply_setbacks(2.0);
        assert!((setback.area() - 96.0).abs() < 1e-6); // (20-4) * (10-4) = 96
    }

    #[test]
    fn test_rotation() {
        let rect = rectangle_centered(10.0, 10.0);
        let rotated = rect.rotate(PI / 4.0);
        assert!((rotated.area() - 100.0).abs() < 1e-6);
    }
}
