//! Template Selection Engine
//!
//! Intelligently selects applicable building templates based on site characteristics,
//! constraints, and market requirements. This is the core of the template-driven architecture.

use crate::analysis::SiteAnalysis;
use crate::types::{
    BuildingTemplate, TemplateRegistry, TemplateCategory, Constraints, ParcelTypology,
};

/// Template selection result with match score
#[derive(Debug, Clone)]
pub struct TemplateMatch {
    pub template: BuildingTemplate,
    pub score: f64,
    pub reasons: Vec<String>,
}

/// Template selector for finding applicable templates
pub struct TemplateSelector<'a> {
    registry: &'a TemplateRegistry,
}

impl<'a> TemplateSelector<'a> {
    pub fn new(registry: &'a TemplateRegistry) -> Self {
        Self { registry }
    }

    /// Select all applicable templates for a site
    pub fn select_templates(
        &self,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> Vec<TemplateMatch> {
        let mut matches: Vec<TemplateMatch> = self
            .registry
            .templates()
            .iter()
            .filter_map(|template| self.evaluate_template(template, site, constraints))
            .collect();

        // Sort by score descending
        matches.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));

        matches
    }

    /// Select templates by category
    pub fn select_by_category(
        &self,
        category: TemplateCategory,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> Vec<TemplateMatch> {
        self.select_templates(site, constraints)
            .into_iter()
            .filter(|m| m.template.category == category)
            .collect()
    }

    /// Get the best matching template
    pub fn select_best(&self, site: &SiteAnalysis, constraints: Option<&Constraints>) -> Option<TemplateMatch> {
        self.select_templates(site, constraints).into_iter().next()
    }

    /// Evaluate a single template against site conditions
    fn evaluate_template(
        &self,
        template: &BuildingTemplate,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> Option<TemplateMatch> {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Check area bounds
        let app = &template.applicability;
        if site.area < app.min_area {
            return None;
        }
        if site.area > app.max_area {
            return None;
        }

        // Area fit score (prefer templates sized for this parcel)
        let area_center = (app.min_area + app.max_area) / 2.0;
        let area_range = app.max_area - app.min_area;
        let area_distance = (site.area - area_center).abs() / area_range;
        let area_score = 1.0 - area_distance.min(1.0);
        score += area_score * 0.25;
        reasons.push(format!("Area fit: {:.0}%", area_score * 100.0));

        // Check aspect ratio if specified
        if let Some(aspect) = &app.aspect_ratio {
            let site_aspect = self.calculate_aspect_ratio(site);
            if site_aspect < aspect.min || site_aspect > aspect.max {
                return None;
            }
            let aspect_center = (aspect.min + aspect.max) / 2.0;
            let aspect_range = aspect.max - aspect.min;
            let aspect_distance = (site_aspect - aspect_center).abs() / aspect_range;
            let aspect_score = 1.0 - aspect_distance.min(1.0);
            score += aspect_score * 0.15;
            reasons.push(format!("Aspect ratio: {:.2}", site_aspect));
        } else {
            score += 0.10; // Neutral score if no aspect requirement
        }

        // Check parcel type compatibility
        if !app.parcel_types.is_empty() {
            let parcel_type_str = self.parcel_typology_to_string(&site.typology);
            if !app.parcel_types.contains(&parcel_type_str) {
                return None;
            }
            score += 0.20;
            reasons.push(format!("Parcel type: {}", parcel_type_str));
        } else {
            score += 0.15;
        }

        // Check width/depth requirements
        if let Some(min_width) = app.min_width {
            let bb = &site.bounding_box;
            if bb.width < min_width {
                return None;
            }
        }
        if let Some(min_depth) = app.min_depth {
            let bb = &site.bounding_box;
            if bb.height < min_depth {
                return None;
            }
        }

        // Check FAR constraints compatibility
        if let Some(constraints) = constraints {
            if let Some(zoning) = &constraints.zoning {
                let max_far = zoning.max_far;

                // Check template FAR requirements
                if let Some(template_max_far) = app.max_far {
                    if max_far < template_max_far * 0.5 {
                        // Site's FAR limit is too low for this template
                        return None;
                    }
                }
                if let Some(template_min_far) = app.min_far {
                    if max_far < template_min_far {
                        // Can't achieve minimum FAR with site constraints
                        return None;
                    }
                }

                // FAR utilization potential score
                let template_far_center = app.min_far.unwrap_or(2.0);
                if max_far >= template_far_center {
                    score += 0.15;
                    reasons.push(format!("FAR compatible: {:.1}", max_far));
                } else {
                    score += 0.05;
                }
            } else {
                score += 0.10;
            }
        } else {
            score += 0.10;
        }

        // Category-based scoring (prefer appropriate category for site size)
        let category_score = self.score_category_fit(&template.category, site);
        score += category_score * 0.15;
        reasons.push(format!("Category: {:?}", template.category));

        Some(TemplateMatch {
            template: template.clone(),
            score,
            reasons,
        })
    }

    /// Calculate site aspect ratio
    fn calculate_aspect_ratio(&self, site: &SiteAnalysis) -> f64 {
        // Use the pre-calculated aspect ratio if available
        if site.aspect_ratio > 0.0 {
            return site.aspect_ratio;
        }
        // Fallback to bounding box calculation
        let bb = &site.bounding_box;
        if bb.height > 0.0 {
            bb.width / bb.height
        } else {
            1.0
        }
    }

    /// Convert parcel typology to string for comparison
    fn parcel_typology_to_string(&self, typology: &ParcelTypology) -> String {
        match typology {
            ParcelTypology::TypeI => "TypeI".to_string(),
            ParcelTypology::TypeII => "TypeII".to_string(),
            ParcelTypology::TypeL => "TypeL".to_string(),
            ParcelTypology::TypeU => "TypeU".to_string(),
            ParcelTypology::TypeO => "TypeO".to_string(),
            ParcelTypology::Irregular => "Irregular".to_string(),
        }
    }

    /// Score how well a category fits the site
    fn score_category_fit(&self, category: &TemplateCategory, site: &SiteAnalysis) -> f64 {
        match category {
            TemplateCategory::Garden => {
                // Garden style works best for smaller sites
                if site.area < 3000.0 {
                    1.0
                } else if site.area < 5000.0 {
                    0.7
                } else {
                    0.3
                }
            }
            TemplateCategory::Wrap => {
                // Wrap works best for medium sites
                if site.area >= 3000.0 && site.area <= 25000.0 {
                    1.0
                } else if site.area < 3000.0 {
                    0.4
                } else {
                    0.6
                }
            }
            TemplateCategory::Podium => {
                // Podium works for medium to large urban sites
                if site.area >= 4000.0 && site.area <= 20000.0 {
                    1.0
                } else if site.area >= 3000.0 {
                    0.7
                } else {
                    0.3
                }
            }
            TemplateCategory::Tower => {
                // Towers work for high-density sites
                if site.area >= 2000.0 {
                    // Smaller sites can have towers if FAR is high
                    0.9
                } else {
                    0.5
                }
            }
        }
    }
}

/// Recommend a category based on site characteristics
pub fn recommend_category(site: &SiteAnalysis, constraints: Option<&Constraints>) -> TemplateCategory {
    let max_far = constraints
        .and_then(|c| c.zoning.as_ref())
        .map(|z| z.max_far)
        .unwrap_or(5.0);

    // High FAR suggests tower
    if max_far >= 8.0 && site.area >= 2000.0 {
        return TemplateCategory::Tower;
    }

    // Large urban sites suggest wrap
    if site.area >= 8000.0 && max_far >= 4.0 {
        return TemplateCategory::Wrap;
    }

    // Medium sites with moderate FAR suggest podium
    if site.area >= 4000.0 && max_far >= 3.5 {
        return TemplateCategory::Podium;
    }

    // Smaller sites with lower FAR suggest garden
    if site.area < 4000.0 || max_far < 3.0 {
        return TemplateCategory::Garden;
    }

    // Default to wrap for versatility
    TemplateCategory::Wrap
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::site_analyzer::{BoundingBox, AnalysisMetadata};

    fn create_test_site(area: f64, typology: ParcelTypology) -> SiteAnalysis {
        let side = (area).sqrt();
        SiteAnalysis {
            area,
            perimeter: side * 4.0,
            typology,
            bounding_box: BoundingBox {
                min_x: 0.0,
                min_y: 0.0,
                max_x: side,
                max_y: side,
                width: side,
                height: side,
            },
            edges: vec![],
            buildable_zone: vec![],
            buildable_area: area * 0.85,
            compatible_buildings: vec![],
            primary_orientation: 0.0,
            aspect_ratio: 1.0,
            compactness: 0.8,
            metadata: AnalysisMetadata {
                vertex_count: 4,
                street_edge_count: 1,
                total_street_length: side,
                is_convex: true,
                is_regular: true,
            },
        }
    }

    #[test]
    fn test_category_recommendation() {
        let small_site = create_test_site(1500.0, ParcelTypology::TypeI);
        assert_eq!(recommend_category(&small_site, None), TemplateCategory::Garden);

        let large_site = create_test_site(15000.0, ParcelTypology::TypeU);
        let constraints = Constraints {
            zoning: Some(crate::types::Zoning {
                max_far: 5.0,
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(recommend_category(&large_site, Some(&constraints)), TemplateCategory::Wrap);
    }
}
