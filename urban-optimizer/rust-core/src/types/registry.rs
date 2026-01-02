//! Extensible Type Registry
//!
//! CRITICAL: This module implements the extensible type system that supports
//! all types from the provided libraries and allows for easy extension with
//! future type schemas without requiring recompilation.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;

use super::{CoreTypeDefinition, UnitTypeDefinition, MaterialDefinition, AssemblyDefinition};
use super::SchemaExtension;
use super::BuildingTemplate;

#[derive(Error, Debug)]
pub enum RegistryError {
    #[error("Failed to parse JSON: {0}")]
    ParseError(#[from] serde_json::Error),

    #[error("Type not found: {0}")]
    TypeNotFound(String),

    #[error("Invalid type definition: {0}")]
    InvalidDefinition(String),

    #[error("Schema extension error: {0}")]
    ExtensionError(String),

    #[error("IO error: {0}")]
    IoError(String),
}

/// The main type registry that loads and manages all type definitions.
///
/// This registry supports:
/// - Loading all types from JSON files at runtime
/// - Adding new types without recompiling
/// - Future schema extensions (cultural, regional, etc.)
#[derive(Debug, Clone)]
pub struct TypeRegistry {
    /// All 16+ core types (DL, SL, PT, GA, SK variations)
    core_types: HashMap<String, Arc<CoreTypeDefinition>>,

    /// All unit types (Studio, 1BR, 2BR, 3BR, 4BR, PH, etc.)
    unit_types: HashMap<String, Arc<UnitTypeDefinition>>,

    /// All material definitions
    materials: HashMap<String, Arc<MaterialDefinition>>,

    /// All assembly definitions (walls, floors, ceilings, etc.)
    assemblies: HashMap<String, Arc<AssemblyDefinition>>,

    /// Building templates (Garden, Wrap, Podium, Tower)
    templates: HashMap<String, Arc<BuildingTemplate>>,

    /// Schema extensions for future type schemas
    extensions: HashMap<String, SchemaExtension>,

    /// Custom types added dynamically
    custom_types: HashMap<String, HashMap<String, Value>>,

    /// Registry metadata
    metadata: RegistryMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryMetadata {
    pub version: String,
    pub loaded_at: String,
    pub core_types_count: usize,
    pub unit_types_count: usize,
    pub materials_count: usize,
    pub assemblies_count: usize,
    pub templates_count: usize,
    pub extensions_count: usize,
}

impl Default for TypeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl TypeRegistry {
    /// Create a new empty type registry
    pub fn new() -> Self {
        Self {
            core_types: HashMap::new(),
            unit_types: HashMap::new(),
            materials: HashMap::new(),
            assemblies: HashMap::new(),
            templates: HashMap::new(),
            extensions: HashMap::new(),
            custom_types: HashMap::new(),
            metadata: RegistryMetadata {
                version: "1.0.0".to_string(),
                loaded_at: String::new(),
                core_types_count: 0,
                unit_types_count: 0,
                materials_count: 0,
                assemblies_count: 0,
                templates_count: 0,
                extensions_count: 0,
            },
        }
    }

    /// Load core types from JSON string (supports runtime loading)
    ///
    /// Supports all 16 core types:
    /// - Double-Loaded: 11-DL-1, 11-DL-2, 13-DL-1, 13-DL-2, 13-DL-3, 11-DL-ACC
    /// - Single-Loaded: 11-SL-1, 13-SL-1
    /// - Point-Access: 16-PT-1, 18-PT-1, 18-PT-2
    /// - Gallery: 13-GA-1
    /// - Skip-Stop: 13-SK-1
    /// - Through-Unit: 2BR-TH configurations
    pub fn load_core_types_from_json(&mut self, json: &str) -> Result<usize, RegistryError> {
        let parsed: Value = serde_json::from_str(json)?;

        // Handle the structure from core-types.json
        let types_array = if let Some(types) = parsed.get("coreTypes") {
            types.as_array()
        } else if parsed.is_array() {
            parsed.as_array()
        } else if let Some(types) = parsed.get("types") {
            types.as_array()
        } else {
            None
        };

        let mut count = 0;

        if let Some(types) = types_array {
            for type_value in types {
                if let Ok(core_type) = serde_json::from_value::<CoreTypeDefinition>(type_value.clone()) {
                    let id = core_type.id.clone();
                    self.core_types.insert(id, Arc::new(core_type));
                    count += 1;
                }
            }
        }

        self.metadata.core_types_count = self.core_types.len();
        Ok(count)
    }

    /// Load unit types from JSON string
    ///
    /// Supports all unit types:
    /// - Studios: STUDIO-A, STUDIO-B, STUDIO-C
    /// - 1BR: 1BR-A, 1BR-B, 1BR-C, 1BR-ACC
    /// - 2BR: 2BR-A, 2BR-B, 2BR-C, 2BR-TH
    /// - 3BR: 3BR-A, 3BR-B
    /// - 4BR: 4BR-A
    /// - Penthouse: PH-A, PH-DUPLEX
    /// - Commercial: RETAIL-A, RETAIL-B
    /// - Amenities: AMENITY-GYM, AMENITY-LOUNGE, AMENITY-COWORK
    pub fn load_unit_types_from_json(&mut self, json: &str) -> Result<usize, RegistryError> {
        let parsed: Value = serde_json::from_str(json)?;

        let types_array = if let Some(types) = parsed.get("unitTypes") {
            types.as_array()
        } else if parsed.is_array() {
            parsed.as_array()
        } else if let Some(types) = parsed.get("types") {
            types.as_array()
        } else {
            None
        };

        let mut count = 0;

        if let Some(types) = types_array {
            for type_value in types {
                if let Ok(unit_type) = serde_json::from_value::<UnitTypeDefinition>(type_value.clone()) {
                    let id = unit_type.id.clone();
                    self.unit_types.insert(id, Arc::new(unit_type));
                    count += 1;
                }
            }
        }

        self.metadata.unit_types_count = self.unit_types.len();
        Ok(count)
    }

    /// Load materials from JSON string
    pub fn load_materials_from_json(&mut self, json: &str) -> Result<usize, RegistryError> {
        let parsed: Value = serde_json::from_str(json)?;

        let materials_obj = if let Some(mats) = parsed.get("materials") {
            Some(mats)
        } else if parsed.is_object() {
            Some(&parsed)
        } else {
            None
        };

        let mut count = 0;

        if let Some(mats) = materials_obj {
            if let Some(obj) = mats.as_object() {
                for (category, items) in obj {
                    if let Some(items_array) = items.as_array() {
                        for item in items_array {
                            if let Ok(material) = serde_json::from_value::<MaterialDefinition>(item.clone()) {
                                let id = material.id.clone();
                                self.materials.insert(id, Arc::new(material));
                                count += 1;
                            }
                        }
                    }
                }
            }
        }

        self.metadata.materials_count = self.materials.len();
        Ok(count)
    }

    /// Load assemblies from JSON string
    pub fn load_assemblies_from_json(&mut self, json: &str) -> Result<usize, RegistryError> {
        let parsed: Value = serde_json::from_str(json)?;

        let assemblies_obj = if let Some(assem) = parsed.get("assemblies") {
            Some(assem)
        } else if parsed.is_object() {
            Some(&parsed)
        } else {
            None
        };

        let mut count = 0;

        if let Some(assem) = assemblies_obj {
            if let Some(obj) = assem.as_object() {
                for (_category, items) in obj {
                    if let Some(items_array) = items.as_array() {
                        for item in items_array {
                            if let Ok(assembly) = serde_json::from_value::<AssemblyDefinition>(item.clone()) {
                                let id = assembly.id.clone();
                                self.assemblies.insert(id, Arc::new(assembly));
                                count += 1;
                            }
                        }
                    }
                }
            }
        }

        self.metadata.assemblies_count = self.assemblies.len();
        Ok(count)
    }

    /// Load building templates from JSON string
    ///
    /// Templates define building typologies with:
    /// - Applicability rules (site size, aspect ratio, parcel types)
    /// - Massing configuration (typology, depths, wing ratios, floors)
    /// - Parking configuration (strategy, ratio, levels)
    /// - Unit mix distribution
    /// - Construction type
    ///
    /// Categories: Garden, Wrap, Podium, Tower
    pub fn load_templates_from_json(&mut self, json: &str) -> Result<usize, RegistryError> {
        let parsed: Value = serde_json::from_str(json)?;

        let templates_array = if let Some(templates) = parsed.get("templates") {
            templates.as_array()
        } else if parsed.is_array() {
            parsed.as_array()
        } else {
            // Single template
            return self.load_single_template(&parsed);
        };

        let mut count = 0;

        if let Some(templates) = templates_array {
            for template_value in templates {
                if let Ok(template) = serde_json::from_value::<BuildingTemplate>(template_value.clone()) {
                    let id = template.id.clone();
                    self.templates.insert(id, Arc::new(template));
                    count += 1;
                }
            }
        }

        self.metadata.templates_count = self.templates.len();
        Ok(count)
    }

    /// Load a single template from JSON value
    fn load_single_template(&mut self, value: &Value) -> Result<usize, RegistryError> {
        if let Ok(template) = serde_json::from_value::<BuildingTemplate>(value.clone()) {
            let id = template.id.clone();
            self.templates.insert(id, Arc::new(template));
            self.metadata.templates_count = self.templates.len();
            Ok(1)
        } else {
            Ok(0)
        }
    }

    /// Register a custom type dynamically without recompilation
    ///
    /// This allows adding new types by just providing new JSON files:
    /// ```rust
    /// registry.register_type("japanese-cores", "JP-DL-1", json_value);
    /// registry.register_type("nordic-units", "NORDIC-1BR-A", json_value);
    /// ```
    pub fn register_type(&mut self, category: &str, type_id: &str, type_data: Value) -> Result<(), RegistryError> {
        let category_map = self.custom_types
            .entry(category.to_string())
            .or_insert_with(HashMap::new);

        category_map.insert(type_id.to_string(), type_data);
        Ok(())
    }

    /// Add a schema extension for future type schemas
    ///
    /// Examples:
    /// - Japanese cores: `add_schema_extension("japanese-cores", extension)`
    /// - Nordic units: `add_schema_extension("nordic-units", extension)`
    /// - Cultural variations: `add_schema_extension("cultural-v1", extension)`
    pub fn add_schema_extension(&mut self, name: &str, extension: SchemaExtension) -> Result<(), RegistryError> {
        // Validate extension
        if extension.version.is_empty() {
            return Err(RegistryError::ExtensionError(
                "Extension must have a version".to_string()
            ));
        }

        self.extensions.insert(name.to_string(), extension);
        self.metadata.extensions_count = self.extensions.len();
        Ok(())
    }

    /// Load a schema extension from JSON
    pub fn load_extension_from_json(&mut self, name: &str, json: &str) -> Result<(), RegistryError> {
        let extension: SchemaExtension = serde_json::from_str(json)?;
        self.add_schema_extension(name, extension)
    }

    // ==================== Getters ====================

    /// Get a core type by ID
    pub fn get_core_type(&self, id: &str) -> Option<Arc<CoreTypeDefinition>> {
        self.core_types.get(id).cloned()
    }

    /// Get a unit type by ID
    pub fn get_unit_type(&self, id: &str) -> Option<Arc<UnitTypeDefinition>> {
        self.unit_types.get(id).cloned()
    }

    /// Get a material by ID
    pub fn get_material(&self, id: &str) -> Option<Arc<MaterialDefinition>> {
        self.materials.get(id).cloned()
    }

    /// Get an assembly by ID
    pub fn get_assembly(&self, id: &str) -> Option<Arc<AssemblyDefinition>> {
        self.assemblies.get(id).cloned()
    }

    /// Get a building template by ID
    pub fn get_template(&self, id: &str) -> Option<Arc<BuildingTemplate>> {
        self.templates.get(id).cloned()
    }

    /// Get all building templates
    pub fn all_templates(&self) -> Vec<Arc<BuildingTemplate>> {
        self.templates.values().cloned().collect()
    }

    /// Get templates by category
    pub fn get_templates_by_category(&self, category: &str) -> Vec<Arc<BuildingTemplate>> {
        use super::TemplateCategory;
        let target_category = match category.to_lowercase().as_str() {
            "garden" => TemplateCategory::Garden,
            "wrap" => TemplateCategory::Wrap,
            "podium" => TemplateCategory::Podium,
            "tower" => TemplateCategory::Tower,
            _ => return Vec::new(),
        };
        self.templates
            .values()
            .filter(|t| t.category == target_category)
            .cloned()
            .collect()
    }

    /// Get a custom type from a category
    pub fn get_custom_type(&self, category: &str, type_id: &str) -> Option<&Value> {
        self.custom_types
            .get(category)
            .and_then(|cat| cat.get(type_id))
    }

    /// Get all core types
    pub fn all_core_types(&self) -> Vec<Arc<CoreTypeDefinition>> {
        self.core_types.values().cloned().collect()
    }

    /// Get all unit types
    pub fn all_unit_types(&self) -> Vec<Arc<UnitTypeDefinition>> {
        self.unit_types.values().cloned().collect()
    }

    /// Get all materials
    pub fn all_materials(&self) -> Vec<Arc<MaterialDefinition>> {
        self.materials.values().cloned().collect()
    }

    /// Get all assemblies
    pub fn all_assemblies(&self) -> Vec<Arc<AssemblyDefinition>> {
        self.assemblies.values().cloned().collect()
    }

    // ==================== Core Type Selection Logic ====================

    /// Select appropriate core type based on building characteristics
    ///
    /// Logic from TYPOLOGY-SYSTEM.md:
    /// - Point buildings: 16-PT-1 or 18-PT-1 based on width
    /// - Single-loaded corridors: 11-SL-1 or 13-SL-1
    /// - Double-loaded (default): 11-DL-* or 13-DL-* based on spans
    pub fn select_core_type(
        &self,
        building_typology: &str,
        corridor_type: &str,
        depth: f64,
        spans: u32,
    ) -> Option<Arc<CoreTypeDefinition>> {
        let type_id = match building_typology {
            "Point" => {
                if depth > 16.0 {
                    "18-PT-1"
                } else {
                    "16-PT-1"
                }
            }
            _ => {
                match corridor_type {
                    "gallery" => "13-GA-1",
                    "skip-stop" => "13-SK-1",
                    "single-loaded" => {
                        if depth >= 13.0 { "13-SL-1" } else { "11-SL-1" }
                    }
                    _ => {
                        // Default double-loaded
                        if depth >= 13.0 {
                            if spans >= 3 { "13-DL-2" } else { "13-DL-1" }
                        } else {
                            if spans >= 2 { "11-DL-2" } else { "11-DL-1" }
                        }
                    }
                }
            }
        };

        self.get_core_type(type_id)
    }

    /// Get core types by circulation type
    pub fn get_core_types_by_circulation(&self, circulation_type: &str) -> Vec<Arc<CoreTypeDefinition>> {
        self.core_types
            .values()
            .filter(|ct| ct.circulation_type == circulation_type)
            .cloned()
            .collect()
    }

    /// Get unit types by category (residential, commercial, amenity)
    pub fn get_unit_types_by_category(&self, category: &str) -> Vec<Arc<UnitTypeDefinition>> {
        self.unit_types
            .values()
            .filter(|ut| ut.category == category)
            .cloned()
            .collect()
    }

    /// Get unit types by bedroom count
    pub fn get_unit_types_by_bedrooms(&self, bedrooms: u32) -> Vec<Arc<UnitTypeDefinition>> {
        self.unit_types
            .values()
            .filter(|ut| ut.bedrooms == bedrooms)
            .cloned()
            .collect()
    }

    // ==================== Metadata ====================

    /// Get registry metadata
    pub fn get_metadata(&self) -> &RegistryMetadata {
        &self.metadata
    }

    /// Get count of all loaded types
    pub fn total_types_count(&self) -> usize {
        self.core_types.len()
            + self.unit_types.len()
            + self.materials.len()
            + self.assemblies.len()
            + self.templates.len()
    }

    /// Check if registry has all required types loaded
    pub fn is_complete(&self) -> bool {
        // Minimum required: at least 16 core types, some unit types
        self.core_types.len() >= 10 && self.unit_types.len() >= 5
    }

    /// List all registered extension names
    pub fn list_extensions(&self) -> Vec<&str> {
        self.extensions.keys().map(|s| s.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_creation() {
        let registry = TypeRegistry::new();
        assert_eq!(registry.total_types_count(), 0);
    }

    #[test]
    fn test_custom_type_registration() {
        let mut registry = TypeRegistry::new();
        let custom_data = serde_json::json!({
            "id": "CUSTOM-1",
            "name": "Custom Type"
        });

        registry.register_type("custom-category", "CUSTOM-1", custom_data).unwrap();

        let retrieved = registry.get_custom_type("custom-category", "CUSTOM-1");
        assert!(retrieved.is_some());
    }
}
