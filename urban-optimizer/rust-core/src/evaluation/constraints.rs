//! Constraint Checking
//!
//! Validates configurations against zoning and design constraints.

use crate::generation::BuildingConfiguration;
use crate::types::{Constraints, Zoning, Setbacks};
use crate::geometry::Polygon;
use serde::{Deserialize, Serialize};

/// Constraint validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstraintValidation {
    pub is_valid: bool,
    pub violations: Vec<ConstraintViolation>,
    pub warnings: Vec<String>,
}

/// A specific constraint violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstraintViolation {
    pub constraint_type: ConstraintType,
    pub description: String,
    pub actual_value: f64,
    pub limit_value: f64,
    pub severity: ViolationSeverity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintType {
    MaxScr,
    MaxFar,
    MaxHeight,
    MaxFloors,
    MinOpenSpace,
    Setback,
    MinCourtyard,
    MaxTravelDistance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViolationSeverity {
    Error,
    Warning,
}

/// Constraint checker
pub struct ConstraintChecker;

impl ConstraintChecker {
    /// Validate a configuration against constraints
    pub fn validate(
        config: &BuildingConfiguration,
        parcel_area: f64,
        constraints: &Constraints,
    ) -> ConstraintValidation {
        let mut violations = Vec::new();
        let mut warnings = Vec::new();

        // Check zoning constraints
        if let Some(ref zoning) = constraints.zoning {
            Self::check_zoning(config, parcel_area, zoning, &mut violations);
        }

        // Check setbacks (simplified - would need buildable zone geometry)
        if let Some(ref setbacks) = constraints.setbacks {
            Self::check_setbacks(config, setbacks, &mut warnings);
        }

        // Check building-specific constraints
        Self::check_building_constraints(config, &mut violations, &mut warnings);

        ConstraintValidation {
            is_valid: violations.is_empty(),
            violations,
            warnings,
        }
    }

    /// Check zoning constraints
    fn check_zoning(
        config: &BuildingConfiguration,
        parcel_area: f64,
        zoning: &Zoning,
        violations: &mut Vec<ConstraintViolation>,
    ) {
        // SCR check
        let scr = if parcel_area > 0.0 {
            config.footprint_area / parcel_area
        } else {
            0.0
        };

        if scr > zoning.max_scr {
            violations.push(ConstraintViolation {
                constraint_type: ConstraintType::MaxScr,
                description: format!("Site coverage ratio exceeds maximum"),
                actual_value: scr,
                limit_value: zoning.max_scr,
                severity: ViolationSeverity::Error,
            });
        }

        // FAR check
        let gfa = config.footprint_area * config.floors as f64;
        let far = if parcel_area > 0.0 {
            gfa / parcel_area
        } else {
            0.0
        };

        if far > zoning.max_far {
            violations.push(ConstraintViolation {
                constraint_type: ConstraintType::MaxFar,
                description: format!("Floor area ratio exceeds maximum"),
                actual_value: far,
                limit_value: zoning.max_far,
                severity: ViolationSeverity::Error,
            });
        }

        // Height check
        let floor_height = 3.0; // Typical floor height
        let ground_height = 4.5;
        let building_height = ground_height + (config.floors - 1) as f64 * floor_height;

        if building_height > zoning.max_height {
            violations.push(ConstraintViolation {
                constraint_type: ConstraintType::MaxHeight,
                description: format!("Building height exceeds maximum"),
                actual_value: building_height,
                limit_value: zoning.max_height,
                severity: ViolationSeverity::Error,
            });
        }

        // Floor count check
        if config.floors > zoning.max_floors {
            violations.push(ConstraintViolation {
                constraint_type: ConstraintType::MaxFloors,
                description: format!("Floor count exceeds maximum"),
                actual_value: config.floors as f64,
                limit_value: zoning.max_floors as f64,
                severity: ViolationSeverity::Error,
            });
        }

        // Open space check
        if let Some(min_open) = zoning.min_open_space {
            let open_space_ratio = 1.0 - scr;
            if open_space_ratio < min_open {
                violations.push(ConstraintViolation {
                    constraint_type: ConstraintType::MinOpenSpace,
                    description: format!("Open space ratio below minimum"),
                    actual_value: open_space_ratio,
                    limit_value: min_open,
                    severity: ViolationSeverity::Error,
                });
            }
        }
    }

    /// Check setback constraints
    fn check_setbacks(
        config: &BuildingConfiguration,
        setbacks: &Setbacks,
        warnings: &mut Vec<String>,
    ) {
        // Simplified setback check - would need actual geometry comparison
        // For now, just add warnings if building is large relative to typical setbacks

        let min_setback = setbacks.front.min(setbacks.rear).min(setbacks.side);

        if min_setback > 0.0 {
            // Check if footprint leaves room for setbacks
            // This is a simplified check
            let footprint_polygon = Polygon::from_coords(&config.footprint);
            let (width, height) = footprint_polygon.bounding_box_size();

            if width > 100.0 || height > 100.0 {
                warnings.push(format!(
                    "Large footprint may conflict with setback requirements"
                ));
            }
        }
    }

    /// Check building-specific constraints
    fn check_building_constraints(
        config: &BuildingConfiguration,
        violations: &mut Vec<ConstraintViolation>,
        warnings: &mut Vec<String>,
    ) {
        // Minimum courtyard size for U and O shapes
        match config.typology {
            crate::types::BuildingTypology::U | crate::types::BuildingTypology::O => {
                let span_length = 6.0;
                let depth = config.variant.depth;

                // Approximate courtyard dimensions
                let spans = &config.variant.spans;
                if spans.len() >= 2 {
                    let courtyard_width = spans[0] as f64 * span_length - 2.0 * depth;
                    let courtyard_height = spans.get(1).copied().unwrap_or(spans[0]) as f64 * span_length - 2.0 * depth;

                    let min_courtyard = 15.0; // Minimum 15m x 15m
                    if courtyard_width < min_courtyard || courtyard_height < min_courtyard {
                        violations.push(ConstraintViolation {
                            constraint_type: ConstraintType::MinCourtyard,
                            description: format!("Courtyard dimensions below minimum (15m x 15m)"),
                            actual_value: courtyard_width.min(courtyard_height),
                            limit_value: min_courtyard,
                            severity: ViolationSeverity::Error,
                        });
                    }
                }
            }
            _ => {}
        }

        // Maximum travel distance check
        let max_travel = 30.0; // meters
        let spans = config.variant.spans.iter().sum::<u32>();
        let building_length = spans as f64 * 6.0;

        if building_length > max_travel * 2.0 {
            warnings.push(format!(
                "Building length ({:.0}m) may exceed maximum travel distance",
                building_length
            ));
        }

        // Efficiency warning for deep buildings
        if config.variant.depth > 16.0 {
            warnings.push(format!(
                "Building depth ({:.0}m) may reduce daylight access",
                config.variant.depth
            ));
        }
    }

    /// Filter configurations that meet all constraints
    pub fn filter_valid<'a>(
        configs: &'a [BuildingConfiguration],
        parcel_area: f64,
        constraints: &Constraints,
    ) -> Vec<&'a BuildingConfiguration> {
        configs
            .iter()
            .filter(|c| {
                let validation = Self::validate(c, parcel_area, constraints);
                validation.is_valid
            })
            .collect()
    }

    /// Quick check if configuration is likely valid (fast pre-filter)
    pub fn quick_check(
        config: &BuildingConfiguration,
        parcel_area: f64,
        constraints: &Constraints,
    ) -> bool {
        if let Some(ref zoning) = constraints.zoning {
            let scr = config.footprint_area / parcel_area;
            if scr > zoning.max_scr {
                return false;
            }

            let far = config.estimated_gfa / parcel_area;
            if far > zoning.max_far {
                return false;
            }

            if config.floors > zoning.max_floors {
                return false;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::BuildingVariant;

    #[test]
    fn test_constraint_validation() {
        let config = BuildingConfiguration {
            id: "test".to_string(),
            typology: crate::types::BuildingTypology::Slab,
            variant: BuildingVariant::new(crate::types::BuildingTypology::Slab, vec![4], 13.0),
            footprint: vec![],
            position: [0.0, 0.0],
            rotation: 0.0,
            mirrored: false,
            footprint_area: 312.0,
            estimated_gfa: 3120.0,
            floors: 10,
            fits_buildable: true,
        };

        let constraints = Constraints {
            zoning: Some(Zoning {
                code: "RH-3".to_string(),
                description: None,
                max_height: 30.0,
                max_floors: 10,
                max_far: 4.5,
                max_scr: 0.65,
                min_open_space: Some(0.15),
            }),
            setbacks: None,
            easements: vec![],
            view_corridors: vec![],
            shadow_limits: None,
        };

        let validation = ConstraintChecker::validate(&config, 1000.0, &constraints);

        // SCR = 312/1000 = 0.312 < 0.65 OK
        // FAR = 3120/1000 = 3.12 < 4.5 OK
        assert!(validation.is_valid);
    }

    #[test]
    fn test_constraint_violation() {
        let config = BuildingConfiguration {
            id: "test".to_string(),
            typology: crate::types::BuildingTypology::Slab,
            variant: BuildingVariant::new(crate::types::BuildingTypology::Slab, vec![4], 13.0),
            footprint: vec![],
            position: [0.0, 0.0],
            rotation: 0.0,
            mirrored: false,
            footprint_area: 700.0, // 70% SCR - exceeds max
            estimated_gfa: 7000.0,
            floors: 10,
            fits_buildable: true,
        };

        let constraints = Constraints {
            zoning: Some(Zoning {
                code: "RH-3".to_string(),
                description: None,
                max_height: 30.0,
                max_floors: 10,
                max_far: 4.5,
                max_scr: 0.65,
                min_open_space: None,
            }),
            setbacks: None,
            easements: vec![],
            view_corridors: vec![],
            shadow_limits: None,
        };

        let validation = ConstraintChecker::validate(&config, 1000.0, &constraints);

        assert!(!validation.is_valid);
        assert!(!validation.violations.is_empty());
        assert!(validation.violations.iter().any(|v| v.constraint_type == ConstraintType::MaxScr));
    }
}
