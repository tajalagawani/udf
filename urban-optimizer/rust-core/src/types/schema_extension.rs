//! Schema Extension Support
//!
//! Enables adding new type schemas without modifying core code.
//! Examples: Japanese cores, Nordic units, cultural variations.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// A schema extension that can add new types to the system
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaExtension {
    /// Extension name
    pub name: String,

    /// Extension version
    pub version: String,

    /// Description
    #[serde(default)]
    pub description: String,

    /// Author/source
    #[serde(default)]
    pub author: String,

    /// Base schema this extends
    #[serde(default)]
    pub extends: Option<String>,

    /// Core types defined in this extension
    #[serde(default)]
    pub core_types: Vec<Value>,

    /// Unit types defined in this extension
    #[serde(default)]
    pub unit_types: Vec<Value>,

    /// Materials defined in this extension
    #[serde(default)]
    pub materials: Vec<Value>,

    /// Assemblies defined in this extension
    #[serde(default)]
    pub assemblies: Vec<Value>,

    /// Custom type categories
    #[serde(default)]
    pub custom_categories: HashMap<String, Vec<Value>>,

    /// Validation rules for this extension
    #[serde(default)]
    pub validation_rules: Vec<ValidationRule>,

    /// Metadata
    pub metadata: Option<ExtensionMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionMetadata {
    /// Creation date
    pub created: String,

    /// Last modified date
    #[serde(default)]
    pub modified: String,

    /// Region/locale this extension targets
    #[serde(default)]
    pub region: Option<String>,

    /// Tags for categorization
    #[serde(default)]
    pub tags: Vec<String>,

    /// Dependencies on other extensions
    #[serde(default)]
    pub dependencies: Vec<ExtensionDependency>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionDependency {
    /// Name of required extension
    pub name: String,

    /// Minimum version required
    pub min_version: String,

    /// Whether optional
    #[serde(default)]
    pub optional: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationRule {
    /// Rule name
    pub name: String,

    /// Rule type
    pub rule_type: ValidationRuleType,

    /// Target field/path
    pub target: String,

    /// Rule parameters
    #[serde(default)]
    pub params: HashMap<String, Value>,

    /// Error message if validation fails
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationRuleType {
    Required,
    Range,
    Pattern,
    OneOf,
    Custom,
}

impl SchemaExtension {
    /// Create a new empty extension
    pub fn new(name: &str, version: &str) -> Self {
        Self {
            name: name.to_string(),
            version: version.to_string(),
            description: String::new(),
            author: String::new(),
            extends: None,
            core_types: Vec::new(),
            unit_types: Vec::new(),
            materials: Vec::new(),
            assemblies: Vec::new(),
            custom_categories: HashMap::new(),
            validation_rules: Vec::new(),
            metadata: Some(ExtensionMetadata {
                created: chrono_lite_now(),
                modified: String::new(),
                region: None,
                tags: Vec::new(),
                dependencies: Vec::new(),
            }),
        }
    }

    /// Add a core type to the extension
    pub fn add_core_type(&mut self, type_def: Value) {
        self.core_types.push(type_def);
    }

    /// Add a unit type to the extension
    pub fn add_unit_type(&mut self, type_def: Value) {
        self.unit_types.push(type_def);
    }

    /// Add a material to the extension
    pub fn add_material(&mut self, material: Value) {
        self.materials.push(material);
    }

    /// Add an assembly to the extension
    pub fn add_assembly(&mut self, assembly: Value) {
        self.assemblies.push(assembly);
    }

    /// Add a custom category type
    pub fn add_custom_type(&mut self, category: &str, type_def: Value) {
        self.custom_categories
            .entry(category.to_string())
            .or_insert_with(Vec::new)
            .push(type_def);
    }

    /// Get total type count
    pub fn total_types(&self) -> usize {
        self.core_types.len()
            + self.unit_types.len()
            + self.materials.len()
            + self.assemblies.len()
            + self.custom_categories.values().map(|v| v.len()).sum::<usize>()
    }

    /// Validate the extension structure
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        if self.name.is_empty() {
            errors.push("Extension name is required".to_string());
        }

        if self.version.is_empty() {
            errors.push("Extension version is required".to_string());
        }

        // Validate core types have required fields
        for (i, ct) in self.core_types.iter().enumerate() {
            if ct.get("id").is_none() {
                errors.push(format!("Core type {} missing 'id' field", i));
            }
        }

        // Validate unit types have required fields
        for (i, ut) in self.unit_types.iter().enumerate() {
            if ut.get("id").is_none() {
                errors.push(format!("Unit type {} missing 'id' field", i));
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Merge another extension into this one
    pub fn merge(&mut self, other: &SchemaExtension) {
        self.core_types.extend(other.core_types.clone());
        self.unit_types.extend(other.unit_types.clone());
        self.materials.extend(other.materials.clone());
        self.assemblies.extend(other.assemblies.clone());

        for (category, types) in &other.custom_categories {
            self.custom_categories
                .entry(category.clone())
                .or_insert_with(Vec::new)
                .extend(types.clone());
        }

        self.validation_rules.extend(other.validation_rules.clone());
    }
}

/// Simple timestamp function (avoids chrono dependency)
fn chrono_lite_now() -> String {
    // Would use actual timestamp in production
    "2024-12-26T00:00:00Z".to_string()
}

/// Example extension for Japanese residential cores
pub fn create_japanese_core_extension() -> SchemaExtension {
    let mut ext = SchemaExtension::new("japanese-cores", "1.0.0");
    ext.description = "Japanese residential core types with tatami-based units".to_string();
    ext.author = "UDF Team".to_string();

    if let Some(ref mut meta) = ext.metadata {
        meta.region = Some("Japan".to_string());
        meta.tags = vec!["residential".to_string(), "japanese".to_string(), "tatami".to_string()];
    }

    // Add example Japanese core type
    ext.add_core_type(serde_json::json!({
        "id": "JP-DL-1",
        "name": "Japanese Double-Loaded Core (Small)",
        "category": "double-loaded",
        "circulationType": "double-loaded",
        "dimensions": {
            "width": 10.0,
            "depth": 11.0,
            "area": 110.0,
            "spans": 2,
            "gridModule": 5.0
        },
        "unitSlots": [
            {
                "id": "slot-1",
                "position": { "x": 2.5, "y": -5.5, "z": 0 },
                "width": 5.0,
                "depth": 5.0,
                "compatibleTypes": ["JP-1LDK", "JP-2LDK"]
            }
        ]
    }));

    // Add example Japanese unit type
    ext.add_unit_type(serde_json::json!({
        "id": "JP-1LDK",
        "name": "Japanese 1LDK (Living-Dining-Kitchen + 1 Bedroom)",
        "category": "residential",
        "bedrooms": 1,
        "bathrooms": 1.0,
        "dimensions": {
            "nfa": 45.0,
            "gfa": 50.0,
            "width": 6.0,
            "depth": 8.0
        },
        "rooms": [
            { "id": "ldk", "name": "LDK", "type": "living", "area": 25.0 },
            { "id": "bedroom", "name": "Bedroom", "type": "bedroom", "area": 12.0 },
            { "id": "bath", "name": "Unit Bath", "type": "bathroom", "area": 4.0 },
            { "id": "genkan", "name": "Genkan", "type": "entry", "area": 2.0 }
        ],
        "targetOccupancy": 2
    }));

    ext
}

/// Example extension for Nordic units with emphasis on natural light
pub fn create_nordic_unit_extension() -> SchemaExtension {
    let mut ext = SchemaExtension::new("nordic-units", "1.0.0");
    ext.description = "Nordic residential units optimized for natural light and energy efficiency".to_string();
    ext.author = "UDF Team".to_string();

    if let Some(ref mut meta) = ext.metadata {
        meta.region = Some("Scandinavia".to_string());
        meta.tags = vec!["residential".to_string(), "nordic".to_string(), "sustainable".to_string()];
    }

    // Add example Nordic unit type
    ext.add_unit_type(serde_json::json!({
        "id": "NORDIC-2BR-A",
        "name": "Nordic 2-Bedroom (Light Optimized)",
        "category": "residential",
        "bedrooms": 2,
        "bathrooms": 1.0,
        "throughUnit": true,
        "dimensions": {
            "nfa": 75.0,
            "gfa": 82.0,
            "width": 8.0,
            "depth": 10.0,
            "floorHeight": 2.9,
            "ceilingHeight": 2.7
        },
        "rooms": [
            { "id": "living", "name": "Stue", "type": "living", "area": 28.0, "naturalLight": true },
            { "id": "master", "name": "Master Bedroom", "type": "bedroom", "area": 16.0, "naturalLight": true },
            { "id": "bedroom2", "name": "Bedroom 2", "type": "bedroom", "area": 12.0, "naturalLight": true },
            { "id": "kitchen", "name": "Kjøkken", "type": "kitchen", "area": 12.0 },
            { "id": "bath", "name": "Bad", "type": "bathroom", "area": 5.0 }
        ],
        "accessibility": {
            "adaCompliant": false,
            "wheelchairAccessible": true,
            "wideDoorways": true
        },
        "economics": {
            "constructionCostPerSqm": 2800,
            "rentalRate": 12000,
            "marketTier": "premium"
        }
    }));

    ext
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extension_creation() {
        let ext = SchemaExtension::new("test-ext", "1.0.0");
        assert_eq!(ext.name, "test-ext");
        assert_eq!(ext.version, "1.0.0");
        assert_eq!(ext.total_types(), 0);
    }

    #[test]
    fn test_japanese_extension() {
        let ext = create_japanese_core_extension();
        assert!(!ext.core_types.is_empty());
        assert!(!ext.unit_types.is_empty());
        assert!(ext.validate().is_ok());
    }

    #[test]
    fn test_nordic_extension() {
        let ext = create_nordic_unit_extension();
        assert!(!ext.unit_types.is_empty());
        assert!(ext.validate().is_ok());
    }

    #[test]
    fn test_extension_merge() {
        let mut ext1 = create_japanese_core_extension();
        let ext2 = create_nordic_unit_extension();

        let initial_count = ext1.total_types();
        ext1.merge(&ext2);

        assert!(ext1.total_types() > initial_count);
    }
}
