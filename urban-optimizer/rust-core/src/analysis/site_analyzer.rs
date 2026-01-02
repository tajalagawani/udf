//! Site Analyzer
//!
//! Analyzes parcel geometry to determine typology and buildable zones.

use crate::geometry::{Polygon, Point2D, calculate_buildable_zone, extract_parcel_edges};
use crate::types::{ParcelTypology, BuildingTypology, ParcelEdge, EdgeType, Setbacks};
use serde::{Deserialize, Serialize};

/// Complete site analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteAnalysis {
    /// Parcel area in square meters
    pub area: f64,

    /// Parcel perimeter in meters
    pub perimeter: f64,

    /// Detected parcel typology
    pub typology: ParcelTypology,

    /// Classified edges
    pub edges: Vec<ParcelEdge>,

    /// Buildable zone polygon after setbacks
    pub buildable_zone: Vec<[f64; 2]>,

    /// Buildable area in square meters
    pub buildable_area: f64,

    /// Compatible building typologies
    pub compatible_buildings: Vec<BuildingTypology>,

    /// Primary orientation angle (degrees from north)
    pub primary_orientation: f64,

    /// Aspect ratio (width/depth)
    pub aspect_ratio: f64,

    /// Compactness score (0-1, 1 being a circle)
    pub compactness: f64,

    /// Bounding box dimensions
    pub bounding_box: BoundingBox,

    /// Analysis metadata
    pub metadata: AnalysisMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundingBox {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisMetadata {
    pub vertex_count: usize,
    pub street_edge_count: usize,
    pub total_street_length: f64,
    pub is_convex: bool,
    pub is_regular: bool,
}

/// Site analyzer for parcel geometry
pub struct SiteAnalyzer;

impl SiteAnalyzer {
    /// Analyze a parcel polygon
    pub fn analyze(polygon: &Polygon, setbacks: &Setbacks, street_sides: &[usize]) -> SiteAnalysis {
        let area = polygon.area();
        let perimeter = polygon.perimeter();

        // Extract and classify edges
        let edges = extract_parcel_edges(polygon, street_sides);

        // Determine typology based on street-facing edges
        let typology = Self::classify_typology(&edges);

        // Calculate buildable zone
        let buildable_polygon = calculate_buildable_zone(
            polygon,
            setbacks.front,
            setbacks.rear,
            setbacks.side,
            street_sides,
        );
        let buildable_area = buildable_polygon.area();
        let buildable_zone = buildable_polygon.to_geojson_coords();

        // Get compatible building types
        let compatible_buildings = typology.compatible_building_types();

        // Calculate orientation
        let primary_orientation = Self::calculate_primary_orientation(polygon);

        // Calculate metrics
        let (width, height) = polygon.bounding_box_size();
        let aspect_ratio = if height > 0.0 { width / height } else { 1.0 };

        let compactness = Self::calculate_compactness(polygon);

        let (min_x, min_y, max_x, max_y) = polygon.bounding_box();
        let bounding_box = BoundingBox {
            min_x,
            min_y,
            max_x,
            max_y,
            width,
            height,
        };

        // Calculate metadata
        let street_edge_count = edges.iter().filter(|e| e.edge_type == EdgeType::Street).count();
        let total_street_length: f64 = edges
            .iter()
            .filter(|e| e.edge_type == EdgeType::Street)
            .map(|e| e.length)
            .sum();

        let metadata = AnalysisMetadata {
            vertex_count: polygon.vertex_count(),
            street_edge_count,
            total_street_length,
            is_convex: polygon.is_convex(),
            is_regular: Self::is_regular_polygon(polygon),
        };

        SiteAnalysis {
            area,
            perimeter,
            typology,
            edges,
            buildable_zone,
            buildable_area,
            compatible_buildings,
            primary_orientation,
            aspect_ratio,
            compactness,
            bounding_box,
            metadata,
        }
    }

    /// Analyze from coordinate array
    pub fn analyze_coords(
        coords: &[[f64; 2]],
        setbacks: &Setbacks,
        street_sides: &[usize],
    ) -> SiteAnalysis {
        let polygon = Polygon::from_coords(coords);
        Self::analyze(&polygon, setbacks, street_sides)
    }

    /// Classify parcel typology based on street-facing edges
    ///
    /// - Type I: 1 street edge
    /// - Type II: 2 parallel street edges
    /// - Type L: 2 adjacent (perpendicular) street edges
    /// - Type U: 3 street edges
    /// - Type O: 4+ street edges (full perimeter)
    pub fn classify_typology(edges: &[ParcelEdge]) -> ParcelTypology {
        let street_edges: Vec<&ParcelEdge> = edges
            .iter()
            .filter(|e| e.edge_type == EdgeType::Street)
            .collect();

        let street_count = street_edges.len();

        match street_count {
            0 | 1 => ParcelTypology::TypeI,
            2 => {
                // Check if parallel or adjacent (L)
                if street_edges.len() >= 2 {
                    let angle_diff = (street_edges[0].angle - street_edges[1].angle).abs();
                    let normalized = if angle_diff > 180.0 {
                        360.0 - angle_diff
                    } else {
                        angle_diff
                    };

                    // If angles differ by ~180° (parallel) or ~0° → Type II
                    // If angles differ by ~90° → Type L
                    if normalized < 30.0 || (180.0 - normalized).abs() < 30.0 {
                        ParcelTypology::TypeII
                    } else if (90.0 - normalized).abs() < 30.0 {
                        ParcelTypology::TypeL
                    } else {
                        // Irregular angle - default to L
                        ParcelTypology::TypeL
                    }
                } else {
                    ParcelTypology::TypeII
                }
            }
            3 => ParcelTypology::TypeU,
            _ => ParcelTypology::TypeO,
        }
    }

    /// Calculate primary orientation (direction of longest edge)
    fn calculate_primary_orientation(polygon: &Polygon) -> f64 {
        let edges = polygon.edges();
        let lengths = polygon.edge_lengths();

        if let Some((idx, _)) = lengths
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        {
            let (start, end) = edges[idx];
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            let angle = dy.atan2(dx).to_degrees();
            // Convert to bearing from north
            (90.0 - angle + 360.0) % 360.0
        } else {
            0.0
        }
    }

    /// Calculate compactness (4 * PI * area / perimeter^2)
    fn calculate_compactness(polygon: &Polygon) -> f64 {
        let area = polygon.area();
        let perimeter = polygon.perimeter();
        if perimeter > 0.0 {
            4.0 * std::f64::consts::PI * area / (perimeter * perimeter)
        } else {
            0.0
        }
    }

    /// Check if polygon is regular (approximately)
    fn is_regular_polygon(polygon: &Polygon) -> bool {
        let lengths = polygon.edge_lengths();
        if lengths.is_empty() {
            return false;
        }

        let avg_length = lengths.iter().sum::<f64>() / lengths.len() as f64;
        let variance: f64 = lengths
            .iter()
            .map(|l| (l - avg_length).powi(2))
            .sum::<f64>()
            / lengths.len() as f64;

        // Consider regular if standard deviation < 10% of mean
        variance.sqrt() < avg_length * 0.1
    }

    /// Infer street sides from polygon and context
    pub fn infer_street_sides(
        polygon: &Polygon,
        street_directions: &[f64], // Angles in degrees from north
    ) -> Vec<usize> {
        let edges = polygon.edges();
        let angles: Vec<f64> = edges
            .iter()
            .map(|(start, end)| {
                let dx = end.x - start.x;
                let dy = end.y - start.y;
                (90.0 - dy.atan2(dx).to_degrees() + 360.0) % 360.0
            })
            .collect();

        let mut street_sides = Vec::new();

        for (i, edge_angle) in angles.iter().enumerate() {
            for &street_dir in street_directions {
                let diff = (edge_angle - street_dir).abs();
                let normalized = if diff > 180.0 { 360.0 - diff } else { diff };

                // Edge is parallel to street if perpendicular to street direction
                if (90.0 - normalized).abs() < 15.0 || (normalized - 90.0).abs() < 15.0 {
                    street_sides.push(i);
                    break;
                }
            }
        }

        // Default: assume first edge faces street
        if street_sides.is_empty() && !edges.is_empty() {
            street_sides.push(0);
        }

        street_sides
    }

    /// Get optimal building orientation for the site
    pub fn optimal_building_orientation(analysis: &SiteAnalysis) -> f64 {
        // Generally align with longest street edge
        let street_edges: Vec<&ParcelEdge> = analysis
            .edges
            .iter()
            .filter(|e| e.edge_type == EdgeType::Street)
            .collect();

        if let Some(longest) = street_edges.iter().max_by(|a, b| {
            a.length.partial_cmp(&b.length).unwrap()
        }) {
            longest.angle
        } else {
            analysis.primary_orientation
        }
    }

    /// Calculate maximum buildable footprint for a typology
    pub fn max_buildable_footprint(
        analysis: &SiteAnalysis,
        building_typology: BuildingTypology,
        depth: f64,
    ) -> f64 {
        match building_typology {
            BuildingTypology::Point => {
                // Point tower: square footprint
                let side = (analysis.buildable_area.sqrt()).min(depth * 1.5);
                side * side
            }
            BuildingTypology::Slab => {
                // Slab: use full buildable width
                let (width, height) = (analysis.bounding_box.width, analysis.bounding_box.height);
                let usable_length = width.max(height) - depth * 0.5; // Account for setbacks
                usable_length * depth
            }
            BuildingTypology::L => {
                // L-shape: two wings
                let buildable = analysis.buildable_area;
                // Approximate: 60% of theoretical max
                buildable * 0.6
            }
            BuildingTypology::U => {
                // U-shape: three wings around courtyard
                let buildable = analysis.buildable_area;
                // Approximate: 50% of theoretical max
                buildable * 0.5
            }
            BuildingTypology::O => {
                // O-shape: perimeter with courtyard
                let buildable = analysis.buildable_area;
                // Approximate: 45% of theoretical max
                buildable * 0.45
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::rectangle;

    #[test]
    fn test_simple_rectangular_parcel() {
        let polygon = rectangle(100.0, 80.0);
        let setbacks = Setbacks {
            front: 3.0,
            rear: 3.0,
            side: 2.0,
            corner: 0.0,
        };

        let analysis = SiteAnalyzer::analyze(&polygon, &setbacks, &[0]);

        assert!((analysis.area - 8000.0).abs() < 1.0);
        assert_eq!(analysis.typology, ParcelTypology::TypeI);
        assert!(analysis.buildable_area < analysis.area);
    }

    #[test]
    fn test_typology_classification() {
        // Type I: single street edge
        let edges_1 = vec![
            ParcelEdge {
                index: 0,
                start: [0.0, 0.0],
                end: [100.0, 0.0],
                length: 100.0,
                angle: 90.0,
                edge_type: EdgeType::Street,
                street: None,
            },
            ParcelEdge {
                index: 1,
                start: [100.0, 0.0],
                end: [100.0, 80.0],
                length: 80.0,
                angle: 0.0,
                edge_type: EdgeType::Property,
                street: None,
            },
        ];
        assert_eq!(SiteAnalyzer::classify_typology(&edges_1), ParcelTypology::TypeI);

        // Type L: two perpendicular street edges
        let edges_l = vec![
            ParcelEdge {
                index: 0,
                start: [0.0, 0.0],
                end: [100.0, 0.0],
                length: 100.0,
                angle: 90.0,
                edge_type: EdgeType::Street,
                street: None,
            },
            ParcelEdge {
                index: 1,
                start: [100.0, 0.0],
                end: [100.0, 80.0],
                length: 80.0,
                angle: 0.0,
                edge_type: EdgeType::Street,
                street: None,
            },
        ];
        assert_eq!(SiteAnalyzer::classify_typology(&edges_l), ParcelTypology::TypeL);
    }

    #[test]
    fn test_compatible_buildings() {
        let polygon = rectangle(100.0, 80.0);
        let setbacks = Setbacks::default();
        let analysis = SiteAnalyzer::analyze(&polygon, &setbacks, &[0, 1]); // Corner lot

        assert!(analysis.compatible_buildings.contains(&BuildingTypology::L));
    }
}
