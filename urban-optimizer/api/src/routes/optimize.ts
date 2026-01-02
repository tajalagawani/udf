/**
 * Optimization Routes
 *
 * Handles parcel optimization requests.
 */

import { Router, Request, Response } from 'express';
import { OptimizerService } from '../services/optimizer.service';
import { asyncHandler, ValidationError, parseWasmError } from '../middleware/error';
import { SiteInput, ApiResponse, OptimizationResult } from '../types';
import { logger } from '../utils/logger';

export function OptimizationRouter(optimizerService: OptimizerService): Router {
  const router = Router();

  /**
   * POST /api/v1/optimize
   * Optimize a parcel for development
   */
  router.post('/', asyncHandler(async (req: Request, res: Response) => {
    const startTime = Date.now();
    const input = req.body as SiteInput;

    // Validate input
    validateOptimizationInput(input);

    logger.info('Starting optimization', {
      polygonVertices: input.polygon.length,
      hasConstraints: !!input.constraints,
      hasPreferences: !!input.preferences
    });

    // Run optimization with proper error handling
    let result: OptimizationResult;
    try {
      result = await optimizerService.optimize(input);
    } catch (error) {
      // Parse WASM errors into user-friendly errors
      throw parseWasmError(error as Error);
    }

    const executionTime = Date.now() - startTime;

    const response: ApiResponse<OptimizationResult> = {
      success: true,
      data: result,
      meta: {
        executionTime,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    logger.info('Optimization completed', {
      executionTime,
      configurationsEvaluated: result.summary?.optimization?.configurationsEvaluated,
      totalUnits: result.summary?.metrics?.totalUnits
    });

    res.json(response);
  }));

  /**
   * POST /api/v1/optimize/batch
   * Optimize multiple parcels
   */
  router.post('/batch', asyncHandler(async (req: Request, res: Response) => {
    const startTime = Date.now();
    const inputs = req.body.parcels as SiteInput[];

    if (!Array.isArray(inputs) || inputs.length === 0) {
      throw new ValidationError('Request must include an array of parcels');
    }

    if (inputs.length > 10) {
      throw new ValidationError('Maximum 10 parcels per batch request');
    }

    // Validate all inputs
    inputs.forEach((input, index) => {
      try {
        validateOptimizationInput(input);
      } catch (err) {
        throw new ValidationError(`Parcel ${index}: ${(err as Error).message}`);
      }
    });

    // Run optimizations with error handling
    const results = await Promise.all(
      inputs.map(async (input, index) => {
        try {
          return await optimizerService.optimize(input);
        } catch (error) {
          const parsedError = parseWasmError(error as Error);
          throw new ValidationError(`Parcel ${index}: ${parsedError.message}`);
        }
      })
    );

    const executionTime = Date.now() - startTime;

    const response: ApiResponse<OptimizationResult[]> = {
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
   * GET /api/v1/optimize/status
   * Check optimizer status
   */
  router.get('/status', (_req: Request, res: Response) => {
    const isReady = optimizerService.isReady();
    const typeCounts = optimizerService.getTypeCounts();

    res.json({
      success: true,
      data: {
        ready: isReady,
        typeCounts,
        version: '1.0.0'
      }
    });
  });

  return router;
}

function validateOptimizationInput(input: SiteInput): void {
  if (!input.polygon) {
    throw new ValidationError('Polygon is required');
  }

  if (!Array.isArray(input.polygon)) {
    throw new ValidationError('Polygon must be an array of coordinates');
  }

  if (input.polygon.length < 3) {
    throw new ValidationError('Polygon must have at least 3 vertices');
  }

  for (let i = 0; i < input.polygon.length; i++) {
    const point = input.polygon[i];
    if (!Array.isArray(point) || point.length !== 2) {
      throw new ValidationError(`Polygon vertex ${i} must be [x, y] coordinate`);
    }
    if (typeof point[0] !== 'number' || typeof point[1] !== 'number') {
      throw new ValidationError(`Polygon vertex ${i} coordinates must be numbers`);
    }
  }

  // Validate constraints if provided
  if (input.constraints?.zoning) {
    const z = input.constraints.zoning;
    if (z.maxHeight !== undefined && z.maxHeight <= 0) {
      throw new ValidationError('maxHeight must be positive');
    }
    if (z.maxFloors !== undefined && z.maxFloors <= 0) {
      throw new ValidationError('maxFloors must be positive');
    }
    if (z.maxFAR !== undefined && z.maxFAR <= 0) {
      throw new ValidationError('maxFAR must be positive');
    }
    if (z.maxSCR !== undefined && (z.maxSCR <= 0 || z.maxSCR > 1)) {
      throw new ValidationError('maxSCR must be between 0 and 1');
    }
  }
}
