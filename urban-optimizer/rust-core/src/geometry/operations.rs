//! Geometry Operations
//!
//! Advanced geometry operations for urban optimization.

use super::{Point2D, Polygon};
use crate::types::{ParcelEdge, EdgeType, StreetInfo};

/// Calculate the angle between two edges (in degrees)
pub fn angle_between_edges(edge1: &(Point2D, Point2D), edge2: &(Point2D, Point2D)) -> f64 {
    let v1 = Point2D::new(edge1.1.x - edge1.0.x, edge1.1.y - edge1.0.y);
    let v2 = Point2D::new(edge2.1.x - edge2.0.x, edge2.1.y - edge2.0.y);

    let dot = v1.dot(&v2);
    let len1 = v1.length();
    let len2 = v2.length();

    if len1 < 1e-10 || len2 < 1e-10 {
        return 0.0;
    }

    let cos_angle = (dot / (len1 * len2)).clamp(-1.0, 1.0);
    cos_angle.acos().to_degrees()
}

/// Check if two edges are parallel (within tolerance in degrees)
pub fn edges_are_parallel(edge1: &(Point2D, Point2D), edge2: &(Point2D, Point2D), tolerance: f64) -> bool {
    let angle = angle_between_edges(edge1, edge2);
    angle < tolerance || (180.0 - angle).abs() < tolerance
}

/// Check if two edges are perpendicular (within tolerance in degrees)
pub fn edges_are_perpendicular(edge1: &(Point2D, Point2D), edge2: &(Point2D, Point2D), tolerance: f64) -> bool {
    let angle = angle_between_edges(edge1, edge2);
    (90.0 - angle).abs() < tolerance
}

/// Calculate the minimum distance from a point to a line segment
pub fn point_to_segment_distance(point: &Point2D, seg_start: &Point2D, seg_end: &Point2D) -> f64 {
    let dx = seg_end.x - seg_start.x;
    let dy = seg_end.y - seg_start.y;
    let len_sq = dx * dx + dy * dy;

    if len_sq < 1e-10 {
        // Segment is a point
        return point.distance_to(seg_start);
    }

    // Calculate parameter t for projection onto line
    let t = ((point.x - seg_start.x) * dx + (point.y - seg_start.y) * dy) / len_sq;

    if t < 0.0 {
        // Closest to start point
        point.distance_to(seg_start)
    } else if t > 1.0 {
        // Closest to end point
        point.distance_to(seg_end)
    } else {
        // Closest to projection on segment
        let proj = Point2D::new(seg_start.x + t * dx, seg_start.y + t * dy);
        point.distance_to(&proj)
    }
}

/// Calculate the minimum distance between two line segments
pub fn segment_to_segment_distance(
    seg1_start: &Point2D,
    seg1_end: &Point2D,
    seg2_start: &Point2D,
    seg2_end: &Point2D,
) -> f64 {
    // Check if segments intersect
    if segments_intersect(seg1_start, seg1_end, seg2_start, seg2_end) {
        return 0.0;
    }

    // Find minimum distance from endpoints to other segment
    let d1 = point_to_segment_distance(seg1_start, seg2_start, seg2_end);
    let d2 = point_to_segment_distance(seg1_end, seg2_start, seg2_end);
    let d3 = point_to_segment_distance(seg2_start, seg1_start, seg1_end);
    let d4 = point_to_segment_distance(seg2_end, seg1_start, seg1_end);

    d1.min(d2).min(d3).min(d4)
}

/// Check if two line segments intersect
pub fn segments_intersect(
    p1: &Point2D,
    p2: &Point2D,
    p3: &Point2D,
    p4: &Point2D,
) -> bool {
    let d1 = cross_product_sign(p3, p4, p1);
    let d2 = cross_product_sign(p3, p4, p2);
    let d3 = cross_product_sign(p1, p2, p3);
    let d4 = cross_product_sign(p1, p2, p4);

    if ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
    {
        return true;
    }

    // Collinear cases
    if d1.abs() < 1e-10 && on_segment(p3, p1, p4) {
        return true;
    }
    if d2.abs() < 1e-10 && on_segment(p3, p2, p4) {
        return true;
    }
    if d3.abs() < 1e-10 && on_segment(p1, p3, p2) {
        return true;
    }
    if d4.abs() < 1e-10 && on_segment(p1, p4, p2) {
        return true;
    }

    false
}

/// Cross product sign (used for intersection tests)
fn cross_product_sign(p1: &Point2D, p2: &Point2D, p3: &Point2D) -> f64 {
    (p2.x - p1.x) * (p3.y - p1.y) - (p2.y - p1.y) * (p3.x - p1.x)
}

/// Check if point q lies on segment pr
fn on_segment(p: &Point2D, q: &Point2D, r: &Point2D) -> bool {
    q.x <= p.x.max(r.x)
        && q.x >= p.x.min(r.x)
        && q.y <= p.y.max(r.y)
        && q.y >= p.y.min(r.y)
}

/// Extract edges from polygon with classification
pub fn extract_parcel_edges(
    polygon: &Polygon,
    street_sides: &[usize],
) -> Vec<ParcelEdge> {
    let edges = polygon.edges();
    let angles = polygon.edge_angles();

    edges
        .iter()
        .enumerate()
        .map(|(i, (start, end))| {
            let edge_type = if street_sides.contains(&i) {
                EdgeType::Street
            } else {
                EdgeType::Property
            };

            ParcelEdge {
                index: i as u32,
                start: start.to_array(),
                end: end.to_array(),
                length: start.distance_to(end),
                angle: angles[i].to_degrees(),
                edge_type,
                street: if edge_type == EdgeType::Street {
                    Some(StreetInfo {
                        name: None,
                        street_type: "local".to_string(),
                        width: 12.0,
                        sidewalk_width: Some(2.0),
                    })
                } else {
                    None
                },
            }
        })
        .collect()
}

/// Calculate the buildable area polygon after applying setbacks
pub fn calculate_buildable_zone(
    parcel: &Polygon,
    front_setback: f64,
    rear_setback: f64,
    side_setback: f64,
    street_sides: &[usize],
) -> Polygon {
    let n = parcel.vertex_count();
    let mut setbacks = vec![side_setback; n];

    for i in 0..n {
        if street_sides.contains(&i) {
            setbacks[i] = front_setback;
        }
    }

    // Assume the edge opposite to the first street edge is the rear
    if !street_sides.is_empty() {
        let first_street = street_sides[0];
        let rear = (first_street + n / 2) % n;
        if !street_sides.contains(&rear) {
            setbacks[rear] = rear_setback;
        }
    }

    parcel.apply_setbacks_per_edge(&setbacks)
}

/// Generate an L-shaped polygon
pub fn create_l_shape(
    wing1_length: f64,
    wing1_depth: f64,
    wing2_length: f64,
    wing2_depth: f64,
) -> Polygon {
    Polygon::new(vec![
        Point2D::new(0.0, 0.0),
        Point2D::new(wing1_length, 0.0),
        Point2D::new(wing1_length, wing1_depth),
        Point2D::new(wing2_depth, wing1_depth),
        Point2D::new(wing2_depth, wing1_depth + wing2_length - wing2_depth),
        Point2D::new(0.0, wing1_depth + wing2_length - wing2_depth),
    ])
}

/// Generate a U-shaped polygon
pub fn create_u_shape(
    total_width: f64,
    total_depth: f64,
    wing_depth: f64,
    courtyard_width: f64,
) -> Polygon {
    let side_width = (total_width - courtyard_width) / 2.0;
    let courtyard_depth = total_depth - wing_depth;

    Polygon::new(vec![
        Point2D::new(0.0, 0.0),
        Point2D::new(total_width, 0.0),
        Point2D::new(total_width, total_depth),
        Point2D::new(total_width - side_width, total_depth),
        Point2D::new(total_width - side_width, wing_depth),
        Point2D::new(side_width, wing_depth),
        Point2D::new(side_width, total_depth),
        Point2D::new(0.0, total_depth),
    ])
}

/// Generate an O-shaped (courtyard) polygon
pub fn create_o_shape(
    total_width: f64,
    total_depth: f64,
    wing_depth: f64,
) -> (Polygon, Polygon) {
    let outer = Polygon::new(vec![
        Point2D::new(0.0, 0.0),
        Point2D::new(total_width, 0.0),
        Point2D::new(total_width, total_depth),
        Point2D::new(0.0, total_depth),
    ]);

    let inner = Polygon::new(vec![
        Point2D::new(wing_depth, wing_depth),
        Point2D::new(total_width - wing_depth, wing_depth),
        Point2D::new(total_width - wing_depth, total_depth - wing_depth),
        Point2D::new(wing_depth, total_depth - wing_depth),
    ]);

    (outer, inner)
}

/// Calculate aspect ratio of a polygon (width / depth based on bounding box)
pub fn calculate_aspect_ratio(polygon: &Polygon) -> f64 {
    let (width, height) = polygon.bounding_box_size();
    if height > 0.0 {
        width / height
    } else {
        1.0
    }
}

/// Find the longest edge of a polygon
pub fn find_longest_edge(polygon: &Polygon) -> Option<(usize, f64)> {
    let lengths = polygon.edge_lengths();
    lengths
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        .map(|(i, &len)| (i, len))
}

/// Find the primary orientation of a polygon (angle of longest edge)
pub fn find_primary_orientation(polygon: &Polygon) -> f64 {
    if let Some((idx, _)) = find_longest_edge(polygon) {
        let angles = polygon.edge_angles();
        angles[idx].to_degrees()
    } else {
        0.0
    }
}

/// Calculate minimum enclosing rectangle area
pub fn minimum_enclosing_rectangle_area(polygon: &Polygon) -> f64 {
    // Simplified: try rotations from 0 to 180 degrees
    let mut min_area = f64::MAX;

    for i in 0..180 {
        let angle = (i as f64).to_radians();
        let rotated = polygon.rotate(angle);
        let (width, height) = rotated.bounding_box_size();
        let area = width * height;
        min_area = min_area.min(area);
    }

    min_area
}

/// Calculate compactness (4 * PI * area / perimeter^2)
/// Circle = 1.0, less compact shapes < 1.0
pub fn calculate_compactness(polygon: &Polygon) -> f64 {
    let area = polygon.area();
    let perimeter = polygon.perimeter();
    if perimeter > 0.0 {
        4.0 * std::f64::consts::PI * area / (perimeter * perimeter)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_l_shape_creation() {
        let l = create_l_shape(30.0, 13.0, 20.0, 13.0);
        assert_eq!(l.vertex_count(), 6);
        assert!(l.area() > 0.0);
    }

    #[test]
    fn test_u_shape_creation() {
        let u = create_u_shape(60.0, 40.0, 13.0, 30.0);
        assert_eq!(u.vertex_count(), 8);
        assert!(u.area() > 0.0);
    }

    #[test]
    fn test_compactness() {
        // Square should be fairly compact
        let square = super::super::rectangle(10.0, 10.0);
        let compactness = calculate_compactness(&square);
        assert!(compactness > 0.7);
        assert!(compactness < 1.0);
    }

    #[test]
    fn test_aspect_ratio() {
        let rect = super::super::rectangle(20.0, 10.0);
        let ratio = calculate_aspect_ratio(&rect);
        assert!((ratio - 2.0).abs() < 1e-10);
    }
}
