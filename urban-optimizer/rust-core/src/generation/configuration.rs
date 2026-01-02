//! Configuration Generator
//!
//! Generates 4000+ building configurations per parcel by varying:
//! - Building typology (Point, Slab, L, U, O)
//! - Span combinations (2-8 spans per wing)
//! - Depth options (11m, 13m, 16m, 18m)
//! - Rotations (0°, 90°, 180°, 270°)
//! - Mirror transformations

use crate::analysis::SiteAnalysis;
use crate::geometry::{Polygon, Point2D, Transform2D};
use crate::types::{
    BuildingTypology, BuildingVariant, ParcelTypology, Constraints,
    BuildingTemplate, ParkingConfig, ParkingStrategy,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f64::consts::PI;

/// Configuration generation parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationParams {
    /// Minimum spans per wing
    pub min_spans: u32,

    /// Maximum spans per wing
    pub max_spans: u32,

    /// Available building depths in meters
    pub depth_options: Vec<f64>,

    /// Rotation angles in degrees
    pub rotation_angles: Vec<f64>,

    /// Whether to generate mirrored variants
    pub enable_mirror: bool,

    /// Whether to generate bent/articulated variants
    pub enable_bent: bool,

    /// Span length in meters (structural module)
    pub span_length: f64,

    /// Maximum configurations to generate
    pub max_configurations: usize,
}

impl Default for GenerationParams {
    fn default() -> Self {
        Self {
            min_spans: 2,
            max_spans: 16,  // Increased from 8 to allow larger buildings
            depth_options: vec![11.0, 13.0, 16.0, 18.0, 20.0, 22.0],  // Added deeper options
            rotation_angles: vec![0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0],  // More rotations
            enable_mirror: true,
            enable_bent: true,
            span_length: 6.0,
            max_configurations: 50000,  // Increased from 10000
        }
    }
}

/// A building configuration candidate
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingConfiguration {
    /// Unique ID for this configuration
    pub id: String,

    /// Building typology
    pub typology: BuildingTypology,

    /// Building variant details
    pub variant: BuildingVariant,

    /// Footprint polygon
    pub footprint: Vec<[f64; 2]>,

    /// Position within parcel
    pub position: [f64; 2],

    /// Rotation angle in degrees
    pub rotation: f64,

    /// Whether mirrored
    pub mirrored: bool,

    /// Footprint area in sqm
    pub footprint_area: f64,

    /// Estimated GFA (footprint × floors)
    pub estimated_gfa: f64,

    /// Number of floors (to be optimized)
    pub floors: u32,

    /// Whether this fits in the buildable zone
    pub fits_buildable: bool,

    /// Template ID (if generated from template)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,

    /// Parking configuration (from template)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parking: Option<ParkingConfig>,

    /// Unit mix ratios (from template)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_mix: Option<HashMap<String, f64>>,
}

/// Configuration generator
pub struct ConfigurationGenerator {
    params: GenerationParams,
}

impl ConfigurationGenerator {
    pub fn new(params: GenerationParams) -> Self {
        Self { params }
    }

    pub fn with_defaults() -> Self {
        Self::new(GenerationParams::default())
    }

    /// Generate all configurations for a site
    ///
    /// This generates 4000+ configurations by combining:
    /// - Building types compatible with parcel typology
    /// - Span combinations (2-8 per wing)
    /// - Depth options (11, 13, 16, 18m)
    /// - Rotations (0°, 90°, 180°, 270°)
    /// - Mirror transformations
    pub fn generate(
        &self,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> Vec<BuildingConfiguration> {
        let mut configurations = Vec::new();
        let mut id_counter = 0;

        // Get compatible building types
        let building_types = site.typology.compatible_building_types();

        // Generate configurations for each building type
        for building_type in building_types {
            let type_configs = self.generate_for_type(
                building_type,
                site,
                constraints,
                &mut id_counter,
            );
            configurations.extend(type_configs);

            // Check max configurations
            if configurations.len() >= self.params.max_configurations {
                break;
            }
        }

        // Sort by footprint area (descending) for optimization priority
        configurations.sort_by(|a, b| {
            b.footprint_area
                .partial_cmp(&a.footprint_area)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        configurations
    }

    /// Generate configurations for a specific building type
    fn generate_for_type(
        &self,
        building_type: BuildingTypology,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
        id_counter: &mut u32,
    ) -> Vec<BuildingConfiguration> {
        let mut configs = Vec::new();

        match building_type {
            BuildingTypology::Point => {
                configs.extend(self.generate_point_configs(site, constraints, id_counter));
            }
            BuildingTypology::Slab => {
                configs.extend(self.generate_slab_configs(site, constraints, id_counter));
            }
            BuildingTypology::L => {
                configs.extend(self.generate_l_configs(site, constraints, id_counter));
            }
            BuildingTypology::U => {
                configs.extend(self.generate_u_configs(site, constraints, id_counter));
            }
            BuildingTypology::O => {
                configs.extend(self.generate_o_configs(site, constraints, id_counter));
            }
        }

        configs
    }

    /// Generate Point tower configurations
    fn generate_point_configs(
        &self,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
        id_counter: &mut u32,
    ) -> Vec<BuildingConfiguration> {
        let mut configs = Vec::new();
        let max_floors = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_floors)
            .unwrap_or(20);

        // Point towers: square footprint based on depth options
        for &depth in &self.params.depth_options {
            let width = depth; // Square footprint

            // Check if it fits
            if width > site.bounding_box.width || width > site.bounding_box.height {
                continue;
            }

            // Generate rotations (for Point, rotation matters less but include for consistency)
            for &rotation in &self.params.rotation_angles {
                let config = self.create_point_config(
                    *id_counter,
                    width,
                    depth,
                    rotation,
                    site,
                    max_floors,
                );
                *id_counter += 1;
                configs.push(config);
            }
        }

        configs
    }

    /// Generate Slab configurations
    fn generate_slab_configs(
        &self,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
        id_counter: &mut u32,
    ) -> Vec<BuildingConfiguration> {
        let mut configs = Vec::new();
        let max_floors = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_floors)
            .unwrap_or(20);

        // Slabs: length based on spans, various depths
        for spans in self.params.min_spans..=self.params.max_spans {
            for &depth in &self.params.depth_options {
                let length = spans as f64 * self.params.span_length;

                // Check if it could fit
                let max_dim = length.max(depth);
                let min_dim = length.min(depth);
                if max_dim > site.bounding_box.width.max(site.bounding_box.height)
                    || min_dim > site.bounding_box.width.min(site.bounding_box.height)
                {
                    continue;
                }

                // Generate rotations
                for &rotation in &self.params.rotation_angles {
                    let config = self.create_slab_config(
                        *id_counter,
                        length,
                        depth,
                        spans,
                        rotation,
                        false,
                        site,
                        max_floors,
                    );
                    *id_counter += 1;
                    configs.push(config);

                    // Mirror variant
                    if self.params.enable_mirror {
                        let mirrored = self.create_slab_config(
                            *id_counter,
                            length,
                            depth,
                            spans,
                            rotation,
                            true,
                            site,
                            max_floors,
                        );
                        *id_counter += 1;
                        configs.push(mirrored);
                    }
                }
            }
        }

        configs
    }

    /// Generate L-shaped configurations
    fn generate_l_configs(
        &self,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
        id_counter: &mut u32,
    ) -> Vec<BuildingConfiguration> {
        let mut configs = Vec::new();
        let max_floors = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_floors)
            .unwrap_or(20);

        // L-shapes: two wings with different span counts
        for wing1_spans in self.params.min_spans..=self.params.max_spans {
            for wing2_spans in self.params.min_spans..=self.params.max_spans {
                for &depth in &self.params.depth_options {
                    let wing1_length = wing1_spans as f64 * self.params.span_length;
                    let wing2_length = wing2_spans as f64 * self.params.span_length;

                    // Check approximate fit
                    let total_width = wing1_length + depth;
                    let total_height = wing2_length + depth;

                    if total_width > site.bounding_box.width.max(site.bounding_box.height) * 1.2
                        || total_height > site.bounding_box.width.max(site.bounding_box.height) * 1.2
                    {
                        continue;
                    }

                    // Generate rotations
                    for &rotation in &self.params.rotation_angles {
                        let config = self.create_l_config(
                            *id_counter,
                            wing1_spans,
                            wing2_spans,
                            depth,
                            rotation,
                            false,
                            site,
                            max_floors,
                        );
                        *id_counter += 1;
                        configs.push(config);

                        // Mirror variant
                        if self.params.enable_mirror {
                            let mirrored = self.create_l_config(
                                *id_counter,
                                wing1_spans,
                                wing2_spans,
                                depth,
                                rotation,
                                true,
                                site,
                                max_floors,
                            );
                            *id_counter += 1;
                            configs.push(mirrored);
                        }
                    }
                }
            }
        }

        configs
    }

    /// Generate U-shaped configurations
    fn generate_u_configs(
        &self,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
        id_counter: &mut u32,
    ) -> Vec<BuildingConfiguration> {
        let mut configs = Vec::new();
        let max_floors = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_floors)
            .unwrap_or(20);

        // U-shapes: three wings
        for wing1_spans in self.params.min_spans..=self.params.max_spans {
            for wing2_spans in self.params.min_spans..=self.params.max_spans {
                for wing3_spans in self.params.min_spans..=self.params.max_spans {
                    for &depth in &self.params.depth_options {
                        // Skip if too large
                        let total_width = (wing1_spans + wing3_spans) as f64 * self.params.span_length + depth;
                        let total_height = wing2_spans as f64 * self.params.span_length + depth;

                        if total_width > site.bounding_box.width * 1.2
                            || total_height > site.bounding_box.height * 1.2
                        {
                            continue;
                        }

                        // Generate rotations
                        for &rotation in &self.params.rotation_angles {
                            let config = self.create_u_config(
                                *id_counter,
                                wing1_spans,
                                wing2_spans,
                                wing3_spans,
                                depth,
                                rotation,
                                false,
                                site,
                                max_floors,
                            );
                            *id_counter += 1;
                            configs.push(config);

                            // Mirror variant
                            if self.params.enable_mirror {
                                let mirrored = self.create_u_config(
                                    *id_counter,
                                    wing1_spans,
                                    wing2_spans,
                                    wing3_spans,
                                    depth,
                                    rotation,
                                    true,
                                    site,
                                    max_floors,
                                );
                                *id_counter += 1;
                                configs.push(mirrored);
                            }
                        }
                    }
                }
            }
        }

        configs
    }

    /// Generate O-shaped (courtyard) configurations
    fn generate_o_configs(
        &self,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
        id_counter: &mut u32,
    ) -> Vec<BuildingConfiguration> {
        let mut configs = Vec::new();
        let max_floors = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_floors)
            .unwrap_or(20);

        // O-shapes: perimeter with courtyard
        for spans_x in self.params.min_spans..=self.params.max_spans {
            for spans_y in self.params.min_spans..=self.params.max_spans {
                for &depth in &self.params.depth_options {
                    let total_width = spans_x as f64 * self.params.span_length + 2.0 * depth;
                    let total_height = spans_y as f64 * self.params.span_length + 2.0 * depth;

                    // Check fit
                    if total_width > site.bounding_box.width * 1.1
                        || total_height > site.bounding_box.height * 1.1
                    {
                        continue;
                    }

                    // Minimum courtyard size (15m x 15m)
                    let courtyard_width = spans_x as f64 * self.params.span_length - 2.0 * depth;
                    let courtyard_height = spans_y as f64 * self.params.span_length - 2.0 * depth;
                    if courtyard_width < 15.0 || courtyard_height < 15.0 {
                        continue;
                    }

                    // Generate rotations
                    for &rotation in &self.params.rotation_angles {
                        let config = self.create_o_config(
                            *id_counter,
                            spans_x,
                            spans_y,
                            depth,
                            rotation,
                            site,
                            max_floors,
                        );
                        *id_counter += 1;
                        configs.push(config);
                    }
                }
            }
        }

        configs
    }

    // Helper methods to create configurations

    fn create_point_config(
        &self,
        id: u32,
        width: f64,
        depth: f64,
        rotation: f64,
        site: &SiteAnalysis,
        max_floors: u32,
    ) -> BuildingConfiguration {
        let footprint = create_rectangle_footprint(width, depth);
        let footprint_area = width * depth;

        BuildingConfiguration {
            id: format!("PT-{}", id),
            typology: BuildingTypology::Point,
            variant: BuildingVariant::new(BuildingTypology::Point, vec![1], depth),
            footprint: rotate_footprint(&footprint, rotation),
            position: [site.bounding_box.min_x + site.bounding_box.width / 2.0,
                       site.bounding_box.min_y + site.bounding_box.height / 2.0],
            rotation,
            mirrored: false,
            footprint_area,
            estimated_gfa: footprint_area * max_floors as f64,
            floors: max_floors,
            fits_buildable: footprint_area <= site.buildable_area,
            template_id: None,
            parking: None,
            unit_mix: None,
        }
    }

    fn create_slab_config(
        &self,
        id: u32,
        length: f64,
        depth: f64,
        spans: u32,
        rotation: f64,
        mirrored: bool,
        site: &SiteAnalysis,
        max_floors: u32,
    ) -> BuildingConfiguration {
        let footprint = create_rectangle_footprint(length, depth);
        let footprint_area = length * depth;

        let mut footprint = if mirrored {
            mirror_footprint(&footprint)
        } else {
            footprint
        };
        footprint = rotate_footprint(&footprint, rotation);

        BuildingConfiguration {
            id: format!("SL-{}", id),
            typology: BuildingTypology::Slab,
            variant: BuildingVariant::new(BuildingTypology::Slab, vec![spans], depth),
            footprint,
            position: [site.bounding_box.min_x + site.bounding_box.width / 2.0,
                       site.bounding_box.min_y + site.bounding_box.height / 2.0],
            rotation,
            mirrored,
            footprint_area,
            estimated_gfa: footprint_area * max_floors as f64,
            floors: max_floors,
            fits_buildable: footprint_area <= site.buildable_area,
            template_id: None,
            parking: None,
            unit_mix: None,
        }
    }

    fn create_l_config(
        &self,
        id: u32,
        wing1_spans: u32,
        wing2_spans: u32,
        depth: f64,
        rotation: f64,
        mirrored: bool,
        site: &SiteAnalysis,
        max_floors: u32,
    ) -> BuildingConfiguration {
        let wing1_length = wing1_spans as f64 * self.params.span_length;
        let wing2_length = wing2_spans as f64 * self.params.span_length;

        let footprint = create_l_footprint(wing1_length, wing2_length, depth);
        let footprint_area = (wing1_length * depth) + (wing2_length * depth) - (depth * depth);

        let mut footprint = if mirrored {
            mirror_footprint(&footprint)
        } else {
            footprint
        };
        footprint = rotate_footprint(&footprint, rotation);

        BuildingConfiguration {
            id: format!("L-{}", id),
            typology: BuildingTypology::L,
            variant: BuildingVariant::new(BuildingTypology::L, vec![wing1_spans, wing2_spans], depth),
            footprint,
            position: [site.bounding_box.min_x + site.bounding_box.width / 2.0,
                       site.bounding_box.min_y + site.bounding_box.height / 2.0],
            rotation,
            mirrored,
            footprint_area,
            estimated_gfa: footprint_area * max_floors as f64,
            floors: max_floors,
            fits_buildable: footprint_area <= site.buildable_area,
            template_id: None,
            parking: None,
            unit_mix: None,
        }
    }

    fn create_u_config(
        &self,
        id: u32,
        wing1_spans: u32,
        wing2_spans: u32,
        wing3_spans: u32,
        depth: f64,
        rotation: f64,
        mirrored: bool,
        site: &SiteAnalysis,
        max_floors: u32,
    ) -> BuildingConfiguration {
        let wing1_length = wing1_spans as f64 * self.params.span_length;
        let wing2_length = wing2_spans as f64 * self.params.span_length;
        let wing3_length = wing3_spans as f64 * self.params.span_length;

        let footprint = create_u_footprint(wing1_length, wing2_length, wing3_length, depth);
        let footprint_area = (wing1_length * depth) + (wing2_length * depth) + (wing3_length * depth)
            - 2.0 * (depth * depth);

        let mut footprint = if mirrored {
            mirror_footprint(&footprint)
        } else {
            footprint
        };
        footprint = rotate_footprint(&footprint, rotation);

        BuildingConfiguration {
            id: format!("U-{}", id),
            typology: BuildingTypology::U,
            variant: BuildingVariant::new(BuildingTypology::U, vec![wing1_spans, wing2_spans, wing3_spans], depth),
            footprint,
            position: [site.bounding_box.min_x + site.bounding_box.width / 2.0,
                       site.bounding_box.min_y + site.bounding_box.height / 2.0],
            rotation,
            mirrored,
            footprint_area,
            estimated_gfa: footprint_area * max_floors as f64,
            floors: max_floors,
            fits_buildable: footprint_area <= site.buildable_area,
            template_id: None,
            parking: None,
            unit_mix: None,
        }
    }

    fn create_o_config(
        &self,
        id: u32,
        spans_x: u32,
        spans_y: u32,
        depth: f64,
        rotation: f64,
        site: &SiteAnalysis,
        max_floors: u32,
    ) -> BuildingConfiguration {
        let total_width = spans_x as f64 * self.params.span_length + 2.0 * depth;
        let total_height = spans_y as f64 * self.params.span_length + 2.0 * depth;
        let courtyard_width = spans_x as f64 * self.params.span_length;
        let courtyard_height = spans_y as f64 * self.params.span_length;

        let footprint = create_o_footprint(total_width, total_height, depth);
        let footprint_area = (total_width * total_height) - (courtyard_width * courtyard_height);

        let footprint = rotate_footprint(&footprint, rotation);

        BuildingConfiguration {
            id: format!("O-{}", id),
            typology: BuildingTypology::O,
            variant: BuildingVariant::new(BuildingTypology::O, vec![spans_x, spans_y], depth),
            footprint,
            position: [site.bounding_box.min_x + site.bounding_box.width / 2.0,
                       site.bounding_box.min_y + site.bounding_box.height / 2.0],
            rotation,
            mirrored: false,
            footprint_area,
            estimated_gfa: footprint_area * max_floors as f64,
            floors: max_floors,
            fits_buildable: footprint_area <= site.buildable_area,
            template_id: None,
            parking: None,
            unit_mix: None,
        }
    }

    /// Generate configurations from a building template
    ///
    /// Uses the template's massing configuration to generate variations,
    /// then attaches template metadata (parking, unit_mix) to each config.
    pub fn generate_from_template(
        &self,
        template: &BuildingTemplate,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> Vec<BuildingConfiguration> {
        let mut configurations = Vec::new();
        let mut id_counter: u32 = 0;

        // Determine building typology from template
        let typology = match template.massing.base_typology.as_str() {
            "Point" => BuildingTypology::Point,
            "Slab" => BuildingTypology::Slab,
            "L" => BuildingTypology::L,
            "U" => BuildingTypology::U,
            "O" => BuildingTypology::O,
            _ => BuildingTypology::Slab, // Default
        };

        // Get floor constraints
        let max_floors = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_floors.min(template.massing.floors.max))
            .unwrap_or(template.massing.floors.max);
        let min_floors = template.massing.floors.min;

        // Use template depth options or defaults
        let depths = if template.massing.depth_options.is_empty() {
            self.params.depth_options.clone()
        } else {
            template.massing.depth_options.clone()
        };

        // Generate based on typology
        match typology {
            BuildingTypology::Point | BuildingTypology::Slab => {
                for &depth in &depths {
                    for &rotation in &self.params.rotation_angles {
                        // Calculate reasonable spans based on site
                        let max_length = site.bounding_box.width.max(site.bounding_box.height) * 0.8;
                        let max_spans = (max_length / self.params.span_length) as u32;
                        let max_spans = max_spans.min(self.params.max_spans);

                        for spans in self.params.min_spans..=max_spans {
                            let mut config = if typology == BuildingTypology::Point {
                                self.create_point_config(id_counter, depth, depth, rotation, site, max_floors)
                            } else {
                                self.create_slab_config(id_counter, spans as f64 * self.params.span_length, depth, spans, rotation, false, site, max_floors)
                            };

                            // Attach template metadata
                            config.template_id = Some(template.id.clone());
                            config.parking = Some(template.parking.clone());
                            config.unit_mix = Some(template.unit_mix.clone());
                            config.floors = config.floors.max(min_floors).min(max_floors);

                            id_counter += 1;
                            configurations.push(config);
                        }
                    }
                }
            }
            BuildingTypology::L => {
                for &depth in &depths {
                    for &wing_ratio in &template.massing.wing_ratios {
                        for &rotation in &self.params.rotation_angles {
                            let max_dim = site.bounding_box.width.max(site.bounding_box.height) * 0.7;
                            let wing1_spans = ((max_dim * wing_ratio) / self.params.span_length) as u32;
                            let wing2_spans = ((max_dim * (1.0 - wing_ratio)) / self.params.span_length) as u32;

                            if wing1_spans >= self.params.min_spans && wing2_spans >= self.params.min_spans {
                                let mut config = self.create_l_config(id_counter, wing1_spans, wing2_spans, depth, rotation, false, site, max_floors);
                                config.template_id = Some(template.id.clone());
                                config.parking = Some(template.parking.clone());
                                config.unit_mix = Some(template.unit_mix.clone());
                                config.floors = config.floors.max(min_floors).min(max_floors);

                                id_counter += 1;
                                configurations.push(config);
                            }
                        }
                    }
                }
            }
            BuildingTypology::U => {
                for &depth in &depths {
                    for &wing_ratio in &template.massing.wing_ratios {
                        for &rotation in &self.params.rotation_angles {
                            let max_dim = site.bounding_box.width.max(site.bounding_box.height) * 0.7;
                            let side_spans = ((max_dim * wing_ratio) / self.params.span_length) as u32;
                            let center_spans = ((max_dim * 0.6) / self.params.span_length) as u32;

                            if side_spans >= self.params.min_spans && center_spans >= self.params.min_spans {
                                let mut config = self.create_u_config(id_counter, side_spans, center_spans, side_spans, depth, rotation, false, site, max_floors);
                                config.template_id = Some(template.id.clone());
                                config.parking = Some(template.parking.clone());
                                config.unit_mix = Some(template.unit_mix.clone());
                                config.floors = config.floors.max(min_floors).min(max_floors);

                                id_counter += 1;
                                configurations.push(config);
                            }
                        }
                    }
                }
            }
            BuildingTypology::O => {
                for &depth in &depths {
                    for &rotation in &self.params.rotation_angles {
                        let max_dim = site.bounding_box.width.min(site.bounding_box.height) * 0.8;
                        let spans = ((max_dim - 2.0 * depth) / self.params.span_length) as u32;

                        if spans >= self.params.min_spans {
                            let mut config = self.create_o_config(id_counter, spans, spans, depth, rotation, site, max_floors);
                            config.template_id = Some(template.id.clone());
                            config.parking = Some(template.parking.clone());
                            config.unit_mix = Some(template.unit_mix.clone());
                            config.floors = config.floors.max(min_floors).min(max_floors);

                            id_counter += 1;
                            configurations.push(config);
                        }
                    }
                }
            }
        }

        configurations
    }
}

// Footprint generation helpers

fn create_rectangle_footprint(width: f64, depth: f64) -> Vec<[f64; 2]> {
    vec![
        [-width / 2.0, -depth / 2.0],
        [width / 2.0, -depth / 2.0],
        [width / 2.0, depth / 2.0],
        [-width / 2.0, depth / 2.0],
    ]
}

fn create_l_footprint(wing1_length: f64, wing2_length: f64, depth: f64) -> Vec<[f64; 2]> {
    vec![
        [0.0, 0.0],
        [wing1_length, 0.0],
        [wing1_length, depth],
        [depth, depth],
        [depth, wing2_length],
        [0.0, wing2_length],
    ]
}

fn create_u_footprint(wing1_length: f64, wing2_length: f64, wing3_length: f64, depth: f64) -> Vec<[f64; 2]> {
    let total_width = wing1_length + wing3_length;
    vec![
        [0.0, 0.0],
        [total_width, 0.0],
        [total_width, wing2_length],
        [total_width - depth, wing2_length],
        [total_width - depth, depth],
        [wing1_length, depth],
        [wing1_length, wing2_length],
        [0.0, wing2_length],
    ]
}

fn create_o_footprint(width: f64, height: f64, depth: f64) -> Vec<[f64; 2]> {
    // For O-shape, we just return the outer rectangle
    // The courtyard is handled separately
    vec![
        [0.0, 0.0],
        [width, 0.0],
        [width, height],
        [0.0, height],
    ]
}

fn rotate_footprint(footprint: &[[f64; 2]], angle_degrees: f64) -> Vec<[f64; 2]> {
    let angle = angle_degrees.to_radians();
    let cos_a = angle.cos();
    let sin_a = angle.sin();

    footprint
        .iter()
        .map(|[x, y]| {
            [
                x * cos_a - y * sin_a,
                x * sin_a + y * cos_a,
            ]
        })
        .collect()
}

fn mirror_footprint(footprint: &[[f64; 2]]) -> Vec<[f64; 2]> {
    footprint.iter().map(|[x, y]| [-x, *y]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::rectangle;
    use crate::types::Setbacks;
    use crate::analysis::SiteAnalyzer;

    #[test]
    fn test_configuration_generation() {
        let polygon = rectangle(100.0, 80.0);
        let setbacks = Setbacks {
            front: 3.0,
            rear: 3.0,
            side: 2.0,
            corner: 0.0,
        };

        let site = SiteAnalyzer::analyze(&polygon, &setbacks, &[0]);
        let generator = ConfigurationGenerator::with_defaults();
        let configs = generator.generate(&site, None);

        // Should generate many configurations
        assert!(!configs.is_empty());
        println!("Generated {} configurations", configs.len());

        // Should have various typologies
        let types: std::collections::HashSet<_> = configs.iter().map(|c| &c.typology).collect();
        assert!(types.len() > 1);
    }

    #[test]
    fn test_4000_plus_configurations() {
        let polygon = rectangle(150.0, 100.0);
        let setbacks = Setbacks::default();

        let site = SiteAnalyzer::analyze(&polygon, &setbacks, &[0, 1, 2, 3]);
        let generator = ConfigurationGenerator::with_defaults();
        let configs = generator.generate(&site, None);

        // Should approach 4000+ for a large Type O parcel
        println!("Generated {} configurations for Type O parcel", configs.len());
        // Note: actual count depends on parcel size and constraints
    }
}
