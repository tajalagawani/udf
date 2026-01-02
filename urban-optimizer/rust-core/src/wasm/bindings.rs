//! WASM Bindings
//!
//! Main entry points for the WebAssembly interface.

use wasm_bindgen::prelude::*;
use crate::types::{SiteInput, TypeRegistry};
use crate::optimization::{Optimizer, OptimizerConfig};
use crate::analysis::SiteAnalyzer;
use serde_json;

/// Initialize panic hook for better error messages in WASM
#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// Main entry point: Optimize a parcel
///
/// Takes a JSON string with site input and returns optimized UDF JSON.
#[wasm_bindgen]
pub fn optimize_parcel(input_json: &str) -> Result<String, JsValue> {
    // Parse input
    let input: SiteInput = serde_json::from_str(input_json)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse input: {}", e)))?;

    // Create optimizer with defaults
    let optimizer = Optimizer::with_defaults();

    // Run optimization
    let result = optimizer.optimize(&input);

    // Serialize result
    serde_json::to_string(&result)
        .map_err(|e| JsValue::from_str(&format!("Failed to serialize result: {}", e)))
}

/// Optimize with custom configuration
#[wasm_bindgen]
pub fn optimize_parcel_with_config(
    input_json: &str,
    config_json: &str,
) -> Result<String, JsValue> {
    // Parse input
    let input: SiteInput = serde_json::from_str(input_json)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse input: {}", e)))?;

    // Parse config
    let config: OptimizerConfig = serde_json::from_str(config_json)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse config: {}", e)))?;

    // Create optimizer
    let optimizer = Optimizer::new(config, TypeRegistry::new());

    // Run optimization
    let result = optimizer.optimize(&input);

    // Serialize result
    serde_json::to_string(&result)
        .map_err(|e| JsValue::from_str(&format!("Failed to serialize result: {}", e)))
}

/// Analyze a site without optimization
#[wasm_bindgen]
pub fn analyze_site(polygon_json: &str) -> Result<String, JsValue> {
    // Parse polygon
    let polygon: Vec<[f64; 2]> = serde_json::from_str(polygon_json)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse polygon: {}", e)))?;

    // Default setbacks
    let setbacks = crate::types::Setbacks {
        front: 3.0,
        rear: 3.0,
        side: 2.0,
        corner: 0.0,
    };

    // Analyze (assume first edge is street)
    let analysis = SiteAnalyzer::analyze_coords(&polygon, &setbacks, &[0]);

    // Serialize result
    serde_json::to_string(&analysis)
        .map_err(|e| JsValue::from_str(&format!("Failed to serialize analysis: {}", e)))
}

/// Urban Optimizer class for stateful operations
#[wasm_bindgen]
pub struct UrbanOptimizer {
    config: OptimizerConfig,
    registry: TypeRegistry,
}

#[wasm_bindgen]
impl UrbanOptimizer {
    /// Create a new optimizer with default configuration
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            config: OptimizerConfig::default(),
            registry: TypeRegistry::new(),
        }
    }

    /// Create optimizer with custom configuration
    #[wasm_bindgen]
    pub fn with_config(config_json: &str) -> Result<UrbanOptimizer, JsValue> {
        let config: OptimizerConfig = serde_json::from_str(config_json)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse config: {}", e)))?;

        Ok(Self {
            config,
            registry: TypeRegistry::new(),
        })
    }

    /// Load core types from JSON
    #[wasm_bindgen]
    pub fn load_core_types(&mut self, json: &str) -> Result<u32, JsValue> {
        self.registry
            .load_core_types_from_json(json)
            .map(|n| n as u32)
            .map_err(|e| JsValue::from_str(&format!("Failed to load core types: {}", e)))
    }

    /// Load unit types from JSON
    #[wasm_bindgen]
    pub fn load_unit_types(&mut self, json: &str) -> Result<u32, JsValue> {
        self.registry
            .load_unit_types_from_json(json)
            .map(|n| n as u32)
            .map_err(|e| JsValue::from_str(&format!("Failed to load unit types: {}", e)))
    }

    /// Load materials from JSON
    #[wasm_bindgen]
    pub fn load_materials(&mut self, json: &str) -> Result<u32, JsValue> {
        self.registry
            .load_materials_from_json(json)
            .map(|n| n as u32)
            .map_err(|e| JsValue::from_str(&format!("Failed to load materials: {}", e)))
    }

    /// Load assemblies from JSON
    #[wasm_bindgen]
    pub fn load_assemblies(&mut self, json: &str) -> Result<u32, JsValue> {
        self.registry
            .load_assemblies_from_json(json)
            .map(|n| n as u32)
            .map_err(|e| JsValue::from_str(&format!("Failed to load assemblies: {}", e)))
    }

    /// Load building templates from JSON
    ///
    /// Templates define building typologies with applicability rules,
    /// massing configuration, parking strategy, and unit mix.
    #[wasm_bindgen]
    pub fn load_templates(&mut self, json: &str) -> Result<u32, JsValue> {
        self.registry
            .load_templates_from_json(json)
            .map(|n| n as u32)
            .map_err(|e| JsValue::from_str(&format!("Failed to load templates: {}", e)))
    }

    /// Load schema extension from JSON
    #[wasm_bindgen]
    pub fn load_extension(&mut self, name: &str, json: &str) -> Result<(), JsValue> {
        self.registry
            .load_extension_from_json(name, json)
            .map_err(|e| JsValue::from_str(&format!("Failed to load extension: {}", e)))
    }

    /// Get count of loaded types
    #[wasm_bindgen]
    pub fn get_type_counts(&self) -> String {
        let metadata = self.registry.get_metadata();
        serde_json::json!({
            "coreTypes": metadata.core_types_count,
            "unitTypes": metadata.unit_types_count,
            "materials": metadata.materials_count,
            "assemblies": metadata.assemblies_count,
            "templates": metadata.templates_count,
            "extensions": metadata.extensions_count,
            "total": self.registry.total_types_count()
        }).to_string()
    }

    /// Get available building templates
    #[wasm_bindgen]
    pub fn get_templates(&self) -> String {
        let templates: Vec<_> = self.registry
            .all_templates()
            .iter()
            .map(|t| serde_json::json!({
                "id": t.id,
                "name": t.name,
                "category": format!("{:?}", t.category).to_lowercase(),
                "applicability": {
                    "minArea": t.applicability.min_area,
                    "maxArea": t.applicability.max_area,
                },
                "parking": {
                    "strategy": t.parking.strategy.as_str(),
                    "ratio": t.parking.ratio,
                },
                "floors": {
                    "min": t.massing.floors.min,
                    "max": t.massing.floors.max,
                }
            }))
            .collect();

        serde_json::to_string(&templates).unwrap_or_else(|_| "[]".to_string())
    }

    /// Run optimization
    #[wasm_bindgen]
    pub fn optimize(&self, input_json: &str) -> Result<String, JsValue> {
        let input: SiteInput = serde_json::from_str(input_json)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse input: {}", e)))?;

        // Validate polygon
        self.validate_polygon(&input.polygon)?;

        let optimizer = Optimizer::new(self.config.clone(), self.registry.clone());
        let result = optimizer.optimize(&input);

        serde_json::to_string(&result)
            .map_err(|e| JsValue::from_str(&format!("Failed to serialize result: {}", e)))
    }

    /// Validate polygon for edge cases
    fn validate_polygon(&self, polygon: &[[f64; 2]]) -> Result<(), JsValue> {
        // Check minimum vertices
        if polygon.len() < 3 {
            return Err(JsValue::from_str("Polygon must have at least 3 vertices"));
        }

        // Calculate area using shoelace formula
        let mut area = 0.0;
        for i in 0..polygon.len() {
            let j = (i + 1) % polygon.len();
            area += polygon[i][0] * polygon[j][1];
            area -= polygon[j][0] * polygon[i][1];
        }
        area = (area / 2.0).abs();

        // Check minimum area (200m²)
        if area < 200.0 {
            return Err(JsValue::from_str(&format!(
                "Parcel too small: {:.0}m² (minimum 200m² required for building placement)",
                area
            )));
        }

        // Calculate bounding box for dimension check
        let min_x = polygon.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        let max_x = polygon.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        let min_y = polygon.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        let max_y = polygon.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);

        let width = max_x - min_x;
        let height = max_y - min_y;
        let min_dimension = width.min(height);

        // Check minimum dimension (10m)
        if min_dimension < 10.0 {
            return Err(JsValue::from_str(&format!(
                "Parcel too narrow: {:.1}m (minimum 10m width required for building placement)",
                min_dimension
            )));
        }

        // Check for degenerate polygon (nearly zero area relative to perimeter)
        let mut perimeter = 0.0;
        for i in 0..polygon.len() {
            let j = (i + 1) % polygon.len();
            let dx = polygon[j][0] - polygon[i][0];
            let dy = polygon[j][1] - polygon[i][1];
            perimeter += (dx * dx + dy * dy).sqrt();
        }

        // Compactness check: circle has max compactness of 1
        let compactness = 4.0 * std::f64::consts::PI * area / (perimeter * perimeter);
        if compactness < 0.01 {
            return Err(JsValue::from_str(
                "Degenerate polygon: shape is too thin or irregular for building placement"
            ));
        }

        Ok(())
    }

    /// Analyze site
    #[wasm_bindgen]
    pub fn analyze(&self, polygon_json: &str) -> Result<String, JsValue> {
        analyze_site(polygon_json)
    }

    /// Get available core types
    #[wasm_bindgen]
    pub fn get_core_types(&self) -> String {
        let types: Vec<_> = self.registry
            .all_core_types()
            .iter()
            .map(|ct| serde_json::json!({
                "id": ct.id,
                "name": ct.name,
                "category": ct.category,
                "circulationType": ct.circulation_type,
                "dimensions": ct.dimensions
            }))
            .collect();

        serde_json::to_string(&types).unwrap_or_else(|_| "[]".to_string())
    }

    /// Get available unit types
    #[wasm_bindgen]
    pub fn get_unit_types(&self) -> String {
        let types: Vec<_> = self.registry
            .all_unit_types()
            .iter()
            .map(|ut| serde_json::json!({
                "id": ut.id,
                "name": ut.name,
                "category": ut.category,
                "bedrooms": ut.bedrooms,
                "dimensions": ut.dimensions
            }))
            .collect();

        serde_json::to_string(&types).unwrap_or_else(|_| "[]".to_string())
    }

    /// Check if registry is complete
    #[wasm_bindgen]
    pub fn is_ready(&self) -> bool {
        self.registry.is_complete()
    }

    /// Get version info
    #[wasm_bindgen]
    pub fn version() -> String {
        serde_json::json!({
            "engine": "Urban Optimizer",
            "version": "1.0.0",
            "rustVersion": "1.75",
            "wasmBindgenVersion": "0.2"
        }).to_string()
    }
}

impl Default for UrbanOptimizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_optimize_parcel() {
        let input = r#"{
            "polygon": [[0, 0], [100, 0], [100, 80], [0, 80]]
        }"#;

        let result = optimize_parcel(input);
        assert!(result.is_ok());

        let output = result.unwrap();
        assert!(output.contains("version"));
        assert!(output.contains("parcels"));
        assert!(output.contains("buildings"));
    }

    #[test]
    fn test_analyze_site() {
        let polygon = r#"[[0, 0], [100, 0], [100, 80], [0, 80]]"#;

        let result = analyze_site(polygon);
        assert!(result.is_ok());

        let output = result.unwrap();
        assert!(output.contains("area"));
        assert!(output.contains("typology"));
    }

    #[test]
    fn test_urban_optimizer_class() {
        let optimizer = UrbanOptimizer::new();
        let counts = optimizer.get_type_counts();
        assert!(counts.contains("total"));
    }
}
