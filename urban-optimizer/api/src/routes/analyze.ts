/**
 * Analysis Routes
 *
 * Handles site analysis requests.
 */

import { Router, Request, Response } from 'express';
import { OptimizerService } from '../services/optimizer.service';
import { asyncHandler, ValidationError } from '../middleware/error';
import { ApiResponse, SiteAnalysis } from '../types';
import { logger } from '../utils/logger';

export function AnalysisRouter(optimizerService: OptimizerService): Router {
  const router = Router();

  /**
   * POST /api/v1/analyze
   * Analyze a site polygon
   */
  router.post('/', asyncHandler(async (req: Request, res: Response) => {
    const startTime = Date.now();
    const { polygon } = req.body;

    // Validate polygon
    validatePolygon(polygon);

    logger.info('Starting site analysis', {
      polygonVertices: polygon.length
    });

    // Run analysis
    const result = await optimizerService.analyze(polygon);

    const executionTime = Date.now() - startTime;

    const response: ApiResponse<SiteAnalysis> = {
      success: true,
      data: result,
      meta: {
        executionTime,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    logger.info('Site analysis completed', {
      executionTime,
      area: result.area,
      typology: result.typology
    });

    res.json(response);
  }));

  /**
   * POST /api/v1/analyze/batch
   * Analyze multiple site polygons
   */
  router.post('/batch', asyncHandler(async (req: Request, res: Response) => {
    const startTime = Date.now();
    const { polygons } = req.body;

    if (!Array.isArray(polygons) || polygons.length === 0) {
      throw new ValidationError('Request must include an array of polygons');
    }

    if (polygons.length > 20) {
      throw new ValidationError('Maximum 20 polygons per batch request');
    }

    // Validate all polygons
    polygons.forEach((polygon, index) => {
      try {
        validatePolygon(polygon);
      } catch (err) {
        throw new ValidationError(`Polygon ${index}: ${(err as Error).message}`);
      }
    });

    // Run analyses
    const results = await Promise.all(
      polygons.map(polygon => optimizerService.analyze(polygon))
    );

    const executionTime = Date.now() - startTime;

    const response: ApiResponse<SiteAnalysis[]> = {
      success: true,
      data: results,
      meta: {
        executionTime,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    res.json(response);
  }));

  /**
   * POST /api/v1/analyze/compatibility
   * Check building type compatibility for a site
   */
  router.post('/compatibility', asyncHandler(async (req: Request, res: Response) => {
    const startTime = Date.now();
    const { polygon, buildingTypes } = req.body;

    validatePolygon(polygon);

    if (!Array.isArray(buildingTypes)) {
      throw new ValidationError('buildingTypes must be an array');
    }

    const analysis = await optimizerService.analyze(polygon);

    // Check compatibility
    const compatibility: Record<string, boolean> = {};
    for (const type of buildingTypes) {
      compatibility[type] = analysis.compatibleBuildings.includes(type);
    }

    const executionTime = Date.now() - startTime;

    const response: ApiResponse<{
      analysis: SiteAnalysis;
      compatibility: Record<string, boolean>;
    }> = {
      success: true,
      data: {
        analysis,
        compatibility
      },
      meta: {
        executionTime,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    res.json(response);
  }));

  return router;
}

function validatePolygon(polygon: unknown): asserts polygon is [number, number][] {
  if (!polygon) {
    throw new ValidationError('Polygon is required');
  }

  if (!Array.isArray(polygon)) {
    throw new ValidationError('Polygon must be an array of coordinates');
  }

  if (polygon.length < 3) {
    throw new ValidationError('Polygon must have at least 3 vertices');
  }

  for (let i = 0; i < polygon.length; i++) {
    const point = polygon[i];
    if (!Array.isArray(point) || point.length !== 2) {
      throw new ValidationError(`Vertex ${i} must be [x, y] coordinate`);
    }
    if (typeof point[0] !== 'number' || typeof point[1] !== 'number') {
      throw new ValidationError(`Vertex ${i} coordinates must be numbers`);
    }
    if (!isFinite(point[0]) || !isFinite(point[1])) {
      throw new ValidationError(`Vertex ${i} coordinates must be finite numbers`);
    }
  }
}
