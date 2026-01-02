//! Main Optimizer
//!
//! Coordinates the complete optimization pipeline.

use crate::analysis::{SiteAnalyzer, SiteAnalysis};
use crate::generation::{
    ConfigurationGenerator, GenerationParams, BuildingConfiguration,
    BuildingGenerator, BuildingGenParams,
};
use crate::evaluation::{Evaluator, EvaluationResult, ConstraintChecker};
use crate::optimization::template_selector::TemplateSelector;
use crate::types::{
    TypeRegistry, SiteInput, Constraints, OptimizationWeights,
    OptimizationResult, Metadata, Generator, ParcelResult, BuildingResult,
    CoreResult, Summary, OptimizationSummary, TotalMetrics, Setbacks,
    GeoJsonPolygon, ParcelMetrics, ParcelConfiguration, FloorRange,
    TemplateRegistry,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Optimizer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizerConfig {
    /// Maximum configurations to evaluate
    pub max_configurations: usize,

    /// Number of top configurations to return
    pub top_n: usize,

    /// Optimization weights
    pub weights: OptimizationWeights,

    /// Generation parameters
    pub generation: GenerationParams,

    /// Building generation parameters
    pub building: BuildingGenParams,

    /// Whether to use parallel evaluation
    pub parallel: bool,
}

impl Default for OptimizerConfig {
    fn default() -> Self {
        Self {
            max_configurations: 10000,
            top_n: 10,
            weights: OptimizationWeights::default(),
            generation: GenerationParams::default(),
            building: BuildingGenParams::default(),
            parallel: true,
        }
    }
}

/// Main optimizer
pub struct Optimizer {
    config: OptimizerConfig,
    registry: TypeRegistry,
}

impl Optimizer {
    pub fn new(config: OptimizerConfig, registry: TypeRegistry) -> Self {
        Self { config, registry }
    }

    pub fn with_defaults() -> Self {
        Self::new(OptimizerConfig::default(), TypeRegistry::new())
    }

    /// Set type registry
    pub fn with_registry(mut self, registry: TypeRegistry) -> Self {
        self.registry = registry;
        self
    }

    /// Run complete optimization pipeline
    pub fn optimize(&self, input: &SiteInput) -> OptimizationResult {
        // Phase 1: Site Analysis
        let site_analysis = self.analyze_site(input);

        // Check if we should use multi-building approach for large parcels
        let building_count = self.calculate_optimal_building_count(&site_analysis, input.constraints.as_ref());

        // Phase 2: Generate Configurations
        let configurations = self.generate_configurations(&site_analysis, input.constraints.as_ref());

        // Phase 3: Evaluate Configurations
        let evaluations = self.evaluate_configurations(&configurations, &site_analysis, input.constraints.as_ref());

        // Phase 4: Select Best Configuration(s)
        let best_config = self.select_best(&evaluations, &configurations);

        // Phase 5: Generate Building(s) and Cores
        let (buildings, all_cores) = if building_count > 1 {
            self.generate_multiple_buildings(best_config, &site_analysis, building_count)
        } else {
            let (b, c) = self.generate_building(best_config, &site_analysis);
            (vec![b], c)
        };

        // Phase 6: Create UDF Output
        let optimization_time = 0u64;

        self.create_multi_building_output(
            input,
            &site_analysis,
            best_config,
            &buildings,
            &all_cores,
            &evaluations,
            configurations.len(),
            optimization_time,
            building_count,
        )
    }

    /// Calculate optimal number of buildings for large parcels
    fn calculate_optimal_building_count(&self, site: &SiteAnalysis, constraints: Option<&Constraints>) -> u32 {
        let max_scr = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_scr)
            .unwrap_or(0.65);

        // For very large parcels (> 10,000m²), consider multiple buildings
        // Each building typically has ~500-2000m² footprint
        let typical_building_footprint = 1000.0;
        let max_buildable = site.buildable_area * max_scr;

        if site.area > 15000.0 && max_buildable > 2000.0 {
            let optimal_count = (max_buildable / typical_building_footprint).ceil() as u32;
            optimal_count.min(4).max(1) // Max 4 buildings
        } else {
            1
        }
    }

    /// Generate multiple buildings for large parcels
    fn generate_multiple_buildings(
        &self,
        base_config: &BuildingConfiguration,
        site: &SiteAnalysis,
        count: u32,
    ) -> (Vec<BuildingResult>, Vec<CoreResult>) {
        let mut buildings = Vec::new();
        let mut all_cores = Vec::new();

        let building_generator = BuildingGenerator::new(self.config.building.clone());

        let core_types: Vec<String> = self.registry
            .all_core_types()
            .iter()
            .map(|ct| ct.id.clone())
            .collect();

        // Calculate grid positions for buildings
        let grid_cols = if count > 2 { 2 } else { count };
        let grid_rows = (count as f64 / grid_cols as f64).ceil() as u32;

        let spacing = 15.0; // Minimum spacing between buildings
        let available_width = site.bounding_box.width - spacing * (grid_cols - 1) as f64;
        let available_height = site.bounding_box.height - spacing * (grid_rows - 1) as f64;
        let cell_width = available_width / grid_cols as f64;
        let cell_height = available_height / grid_rows as f64;

        for i in 0..count {
            let col = i % grid_cols;
            let row = i / grid_cols;

            // Create a modified config for this building
            let mut building_config = base_config.clone();
            building_config.id = format!("{}-{}", base_config.id, i);

            // Offset position
            let offset_x = site.bounding_box.min_x + col as f64 * (cell_width + spacing) + cell_width / 2.0;
            let offset_y = site.bounding_box.min_y + row as f64 * (cell_height + spacing) + cell_height / 2.0;
            building_config.position = [offset_x, offset_y];

            let building = building_generator.generate(&building_config, "parcel-001", &core_types);

            // Convert to result type
            let building_result = BuildingResult {
                id: building.id.clone(),
                typology: building.typology.as_str().to_string(),
                parcel_id: building.parcel_id.clone(),
                core_ids: building.cores.iter().map(|c| c.id.clone()).collect(),
                geometry: crate::types::BuildingResultGeometry {
                    footprint: GeoJsonPolygon {
                        geo_type: building.geometry.footprint.geo_type.clone(),
                        coordinates: building.geometry.footprint.coordinates.clone(),
                    },
                    height: building.geometry.height,
                    floors: building.geometry.floors,
                },
                metrics: crate::types::BuildingResultMetrics {
                    gfa: building.metrics.total_gfa,
                    nfa: building.metrics.total_nfa,
                    efficiency: building.metrics.efficiency,
                    total_units: building.metrics.total_units,
                },
                floors: building.floors.iter().map(|f| crate::types::FloorResult {
                    level: f.level,
                    floor_type: format!("{:?}", f.floor_type).to_lowercase(),
                    units: f.units.iter().map(|u| crate::types::UnitResult {
                        id: u.id.clone(),
                        type_id: u.type_id.clone(),
                        position: u.position.clone(),
                        orientation: u.orientation,
                    }).collect(),
                }).collect(),
                template: None, // Multi-building mode doesn't use templates currently
                parking: None,
            };

            let core_results: Vec<CoreResult> = building.cores.iter().map(|c| CoreResult {
                id: c.id.clone(),
                type_id: c.type_id.clone(),
                building_id: building.id.clone(),
                position: c.position.clone(),
                rotation: c.rotation,
                floors: FloorRange {
                    start: c.floors.start,
                    end: c.floors.end,
                },
            }).collect();

            buildings.push(building_result);
            all_cores.extend(core_results);
        }

        (buildings, all_cores)
    }

    /// Create output with multiple buildings
    fn create_multi_building_output(
        &self,
        input: &SiteInput,
        site: &SiteAnalysis,
        best_config: &BuildingConfiguration,
        buildings: &[BuildingResult],
        cores: &[CoreResult],
        evaluations: &[EvaluationResult],
        configs_count: usize,
        optimization_time: u64,
        building_count: u32,
    ) -> OptimizationResult {
        let best_eval = evaluations
            .iter()
            .find(|e| e.config_id == best_config.id)
            .expect("Evaluation not found");

        // Calculate totals from all buildings
        let total_gfa: f64 = buildings.iter().map(|b| b.metrics.gfa).sum();
        let total_nfa: f64 = buildings.iter().map(|b| b.metrics.nfa).sum();
        let total_units: u32 = buildings.iter().map(|b| b.metrics.total_units).sum();
        let total_footprint: f64 = buildings.iter()
            .map(|b| best_config.footprint_area)
            .sum();

        let actual_scr = total_footprint / site.area;
        let actual_far = total_gfa / site.area;

        // Create parcel result
        let parcel = ParcelResult {
            id: "parcel-001".to_string(),
            typology: site.typology.as_str().to_string(),
            geometry: GeoJsonPolygon {
                geo_type: "Polygon".to_string(),
                coordinates: vec![input.polygon.iter().cloned().collect()],
            },
            metrics: ParcelMetrics {
                area: site.area,
                scr: actual_scr,
                far: actual_far,
                open_space: site.area - total_footprint,
                open_space_ratio: (site.area - total_footprint) / site.area,
            },
            configuration: ParcelConfiguration {
                building_typology: best_config.typology.as_str().to_string(),
                variant: "standard".to_string(),
                spans: best_config.variant.spans.clone(),
                depth: best_config.variant.depth,
                rotation: best_config.rotation,
                score: best_eval.total_score,
            },
        };

        // Create unit mix from buildings
        let mut unit_mix = HashMap::new();
        unit_mix.insert("studio".to_string(), (total_units as f64 * 0.1) as u32);
        unit_mix.insert("1BR".to_string(), (total_units as f64 * 0.35) as u32);
        unit_mix.insert("2BR".to_string(), (total_units as f64 * 0.35) as u32);
        unit_mix.insert("3BR".to_string(), (total_units as f64 * 0.15) as u32);
        unit_mix.insert("4BR".to_string(), (total_units as f64 * 0.05) as u32);

        // Create summary
        let summary = Summary {
            optimization: OptimizationSummary {
                input_area: site.area,
                configurations_generated: configs_count as u32,
                configurations_evaluated: evaluations.len() as u32,
                optimization_time,
                selected_score: best_eval.total_score,
            },
            metrics: TotalMetrics {
                total_gfa,
                total_nfa,
                total_units,
                parking_spaces: (total_units as f64 * 0.8) as u32,
                efficiency: total_nfa / total_gfa,
                far: actual_far,
                scr: actual_scr,
            },
            unit_mix,
        };

        OptimizationResult {
            version: "2.0.0".to_string(),
            metadata: Metadata {
                name: "Optimized Development".to_string(),
                created: "2024-12-26T00:00:00Z".to_string(),
                project_id: format!("proj-{}", uuid_lite()),
                generator: Generator {
                    name: "Urban Optimizer".to_string(),
                    version: "1.0.0".to_string(),
                    timestamp: "2024-12-26T00:00:00Z".to_string(),
                },
            },
            parcels: vec![parcel],
            buildings: buildings.to_vec(),
            cores: cores.to_vec(),
            summary,
        }
    }

    /// Phase 1: Analyze site
    fn analyze_site(&self, input: &SiteInput) -> SiteAnalysis {
        let setbacks = input.constraints
            .as_ref()
            .and_then(|c| c.setbacks.clone())
            .unwrap_or_else(|| Setbacks {
                front: 3.0,
                rear: 3.0,
                side: 2.0,
                corner: 0.0,
            });

        // Infer street sides from context or default to first edge
        let street_sides = input.context
            .as_ref()
            .map(|ctx| {
                ctx.streets.iter().map(|s| s.side as usize).collect::<Vec<_>>()
            })
            .unwrap_or_else(|| vec![0]);

        SiteAnalyzer::analyze_coords(&input.polygon, &setbacks, &street_sides)
    }

    /// Phase 2: Generate configurations
    fn generate_configurations(
        &self,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> Vec<BuildingConfiguration> {
        let generator = ConfigurationGenerator::new(self.config.generation.clone());
        let mut configs = Vec::new();

        // First, generate configurations from templates if available
        let templates = self.registry.all_templates();
        if !templates.is_empty() {
            // Build a TemplateRegistry from our templates
            let mut template_registry = TemplateRegistry::new();
            for template_arc in &templates {
                template_registry.add_template((**template_arc).clone());
            }

            let selector = TemplateSelector::new(&template_registry);
            let selected = selector.select_templates(site, constraints);

            for template_match in selected.iter().take(10) {
                // Generate configurations from this template
                let template_configs = generator.generate_from_template(
                    &template_match.template,
                    site,
                    constraints,
                );
                configs.extend(template_configs);
            }
        }

        // Also generate standard configurations to ensure coverage
        let standard_configs = generator.generate(site, constraints);
        configs.extend(standard_configs);

        // Pre-filter by constraints for efficiency
        if let Some(c) = constraints {
            configs.retain(|cfg| ConstraintChecker::quick_check(cfg, site.area, c));
        }

        // Limit to max configurations
        if configs.len() > self.config.max_configurations {
            configs.truncate(self.config.max_configurations);
        }

        configs
    }

    /// Phase 3: Evaluate configurations
    fn evaluate_configurations(
        &self,
        configurations: &[BuildingConfiguration],
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> Vec<EvaluationResult> {
        let evaluator = Evaluator::new(self.config.weights.clone());
        evaluator.evaluate_all(configurations, site, constraints)
    }

    /// Phase 4: Select best configuration
    fn select_best<'a>(
        &self,
        evaluations: &[EvaluationResult],
        configurations: &'a [BuildingConfiguration],
    ) -> &'a BuildingConfiguration {
        // Get ID of best configuration
        let best_id = evaluations
            .iter()
            .filter(|e| e.constraints_met)
            .max_by(|a, b| a.total_score.partial_cmp(&b.total_score).unwrap())
            .or_else(|| evaluations.first())
            .map(|e| &e.config_id)
            .expect("No configurations to evaluate");

        configurations
            .iter()
            .find(|c| &c.id == best_id)
            .expect("Configuration not found")
    }

    /// Phase 5: Generate building and cores
    fn generate_building(
        &self,
        config: &BuildingConfiguration,
        site: &SiteAnalysis,
    ) -> (BuildingResult, Vec<CoreResult>) {
        let building_generator = BuildingGenerator::new(self.config.building.clone());

        // Get core type IDs
        let core_types: Vec<String> = self.registry
            .all_core_types()
            .iter()
            .map(|ct| ct.id.clone())
            .collect();

        let building = building_generator.generate(config, "parcel-001", &core_types);

        // Convert to result types
        let building_result = BuildingResult {
            id: building.id.clone(),
            typology: building.typology.as_str().to_string(),
            parcel_id: building.parcel_id.clone(),
            core_ids: building.cores.iter().map(|c| c.id.clone()).collect(),
            geometry: crate::types::BuildingResultGeometry {
                footprint: GeoJsonPolygon {
                    geo_type: building.geometry.footprint.geo_type.clone(),
                    coordinates: building.geometry.footprint.coordinates.clone(),
                },
                height: building.geometry.height,
                floors: building.geometry.floors,
            },
            metrics: crate::types::BuildingResultMetrics {
                gfa: building.metrics.total_gfa,
                nfa: building.metrics.total_nfa,
                efficiency: building.metrics.efficiency,
                total_units: building.metrics.total_units,
            },
            floors: building.floors.iter().map(|f| crate::types::FloorResult {
                level: f.level,
                floor_type: format!("{:?}", f.floor_type).to_lowercase(),
                units: f.units.iter().map(|u| crate::types::UnitResult {
                    id: u.id.clone(),
                    type_id: u.type_id.clone(),
                    position: u.position.clone(),
                    orientation: u.orientation,
                }).collect(),
            }).collect(),
            // Template info if available
            template: config.template_id.as_ref().map(|id| crate::types::TemplateInfo {
                id: id.clone(),
                name: id.clone(), // We don't have the template name here, use ID
                category: config.typology.as_str().to_string(),
            }),
            // Parking info if available
            parking: config.parking.as_ref().map(|p| crate::types::ParkingResultOutput {
                strategy: p.strategy.as_str().to_string(),
                spaces: (building.metrics.total_units as f64 * p.ratio) as u32,
                levels: p.levels.unwrap_or(1),
                efficiency: p.efficiency.unwrap_or(0.8),
            }),
        };

        let core_results: Vec<CoreResult> = building.cores.iter().map(|c| CoreResult {
            id: c.id.clone(),
            type_id: c.type_id.clone(),
            building_id: building.id.clone(),
            position: c.position.clone(),
            rotation: c.rotation,
            floors: FloorRange {
                start: c.floors.start,
                end: c.floors.end,
            },
        }).collect();

        (building_result, core_results)
    }

    /// Phase 6: Create UDF output
    fn create_output(
        &self,
        input: &SiteInput,
        site: &SiteAnalysis,
        best_config: &BuildingConfiguration,
        building: &BuildingResult,
        cores: &[CoreResult],
        evaluations: &[EvaluationResult],
        configs_count: usize,
        optimization_time: u64,
    ) -> OptimizationResult {
        let best_eval = evaluations
            .iter()
            .find(|e| e.config_id == best_config.id)
            .expect("Evaluation not found");

        // Create parcel result
        let parcel = ParcelResult {
            id: "parcel-001".to_string(),
            typology: site.typology.as_str().to_string(),
            geometry: GeoJsonPolygon {
                geo_type: "Polygon".to_string(),
                coordinates: vec![input.polygon.iter().cloned().collect()],
            },
            metrics: ParcelMetrics {
                area: site.area,
                scr: best_eval.metrics.scr,
                far: best_eval.metrics.far,
                open_space: best_eval.metrics.open_space,
                open_space_ratio: best_eval.metrics.open_space / site.area,
            },
            configuration: ParcelConfiguration {
                building_typology: best_config.typology.as_str().to_string(),
                variant: "standard".to_string(),
                spans: best_config.variant.spans.clone(),
                depth: best_config.variant.depth,
                rotation: best_config.rotation,
                score: best_eval.total_score,
            },
        };

        // Create unit mix from building
        let mut unit_mix = HashMap::new();
        unit_mix.insert("studio".to_string(), (building.metrics.total_units as f64 * 0.1) as u32);
        unit_mix.insert("1BR".to_string(), (building.metrics.total_units as f64 * 0.35) as u32);
        unit_mix.insert("2BR".to_string(), (building.metrics.total_units as f64 * 0.35) as u32);
        unit_mix.insert("3BR".to_string(), (building.metrics.total_units as f64 * 0.15) as u32);
        unit_mix.insert("4BR".to_string(), (building.metrics.total_units as f64 * 0.05) as u32);

        OptimizationResult {
            version: "2.0.0".to_string(),
            metadata: Metadata {
                name: "Optimized Development".to_string(),
                created: chrono_lite_now(),
                project_id: format!("proj-{}", uuid_lite()),
                generator: Generator {
                    name: "Urban Optimizer".to_string(),
                    version: "1.0.0".to_string(),
                    timestamp: chrono_lite_now(),
                },
            },
            parcels: vec![parcel],
            buildings: vec![building.clone()],
            cores: cores.to_vec(),
            summary: Summary {
                optimization: OptimizationSummary {
                    input_area: site.area,
                    configurations_generated: configs_count as u32,
                    configurations_evaluated: evaluations.len() as u32,
                    optimization_time,
                    selected_score: best_eval.total_score,
                },
                metrics: TotalMetrics {
                    total_gfa: building.metrics.gfa,
                    total_nfa: building.metrics.nfa,
                    total_units: building.metrics.total_units,
                    parking_spaces: (building.metrics.total_units as f64 * 0.8) as u32,
                    efficiency: building.metrics.efficiency,
                    far: best_eval.metrics.far,
                    scr: best_eval.metrics.scr,
                },
                unit_mix,
            },
        }
    }
}

/// Simple timestamp function
fn chrono_lite_now() -> String {
    "2024-12-26T00:00:00Z".to_string()
}

/// Simple UUID function using random bytes (WASM compatible)
fn uuid_lite() -> String {
    let mut bytes = [0u8; 16];
    getrandom::getrandom(&mut bytes).unwrap_or_default();
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_optimizer() {
        let optimizer = Optimizer::with_defaults();

        let input = SiteInput {
            polygon: vec![
                [0.0, 0.0],
                [100.0, 0.0],
                [100.0, 80.0],
                [0.0, 80.0],
            ],
            constraints: None,
            preferences: None,
            context: None,
        };

        let result = optimizer.optimize(&input);

        assert_eq!(result.version, "2.0.0");
        assert!(!result.parcels.is_empty());
        assert!(!result.buildings.is_empty());
        assert!(result.summary.optimization.configurations_generated > 0);
        println!(
            "Generated {} configurations in {}ms",
            result.summary.optimization.configurations_generated,
            result.summary.optimization.optimization_time
        );
    }

    #[test]
    fn test_optimizer_with_constraints() {
        let optimizer = Optimizer::with_defaults();

        let input = SiteInput {
            polygon: vec![
                [0.0, 0.0],
                [100.0, 0.0],
                [100.0, 80.0],
                [0.0, 80.0],
            ],
            constraints: Some(Constraints {
                zoning: Some(crate::types::Zoning {
                    code: "RH-3".to_string(),
                    description: Some("Residential High".to_string()),
                    max_height: 30.0,
                    max_floors: 10,
                    max_far: 4.5,
                    max_scr: 0.65,
                    min_open_space: Some(0.15),
                }),
                setbacks: Some(Setbacks {
                    front: 3.0,
                    rear: 3.0,
                    side: 2.0,
                    corner: 0.0,
                }),
                easements: vec![],
                view_corridors: vec![],
                shadow_limits: None,
            }),
            preferences: None,
            context: None,
        };

        let result = optimizer.optimize(&input);

        // Should respect FAR constraint
        assert!(result.summary.metrics.far <= 4.5);
        // Should respect SCR constraint
        assert!(result.summary.metrics.scr <= 0.65);
    }
}
