/**
 * Library Routes
 *
 * Handles type library queries and extensions.
 */

import { Router, Request, Response } from 'express';
import { OptimizerService } from '../services/optimizer.service';
import { asyncHandler, ValidationError } from '../middleware/error';
import { ApiResponse, CoreTypeDefinition, UnitTypeDefinition } from '../types';
import { logger } from '../utils/logger';

export function LibraryRouter(optimizerService: OptimizerService): Router {
  const router = Router();

  /**
   * GET /api/v1/libraries
   * Get library overview and counts
   */
  router.get('/', (_req: Request, res: Response) => {
    const typeCounts = optimizerService.getTypeCounts();

    const response: ApiResponse<{
      counts: Record<string, number>;
      version: string;
    }> = {
      success: true,
      data: {
        counts: typeCounts,
        version: '1.0.0'
      },
      meta: {
        executionTime: 0,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    res.json(response);
  });

  /**
   * GET /api/v1/libraries/core-types
   * Get all core types
   */
  router.get('/core-types', (_req: Request, res: Response) => {
    const coreTypes = optimizerService.getCoreTypes();

    const response: ApiResponse<CoreTypeDefinition[]> = {
      success: true,
      data: coreTypes,
      meta: {
        executionTime: 0,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    res.json(response);
  });

  /**
   * GET /api/v1/libraries/core-types/:id
   * Get a specific core type by ID
   */
  router.get('/core-types/:id', (req: Request, res: Response) => {
    const { id } = req.params;
    const coreTypes = optimizerService.getCoreTypes();
    const coreType = coreTypes.find(ct => ct.id === id);

    if (!coreType) {
      res.status(404).json({
        success: false,
        error: {
          code: 'NOT_FOUND',
          message: `Core type '${id}' not found`
        }
      });
      return;
    }

    const response: ApiResponse<CoreTypeDefinition> = {
      success: true,
      data: coreType,
      meta: {
        executionTime: 0,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    res.json(response);
  });

  /**
   * GET /api/v1/libraries/unit-types
   * Get all unit types
   */
  router.get('/unit-types', (_req: Request, res: Response) => {
    const unitTypes = optimizerService.getUnitTypes();

    const response: ApiResponse<UnitTypeDefinition[]> = {
      success: true,
      data: unitTypes,
      meta: {
        executionTime: 0,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    res.json(response);
  });

  /**
   * GET /api/v1/libraries/unit-types/:id
   * Get a specific unit type by ID
   */
  router.get('/unit-types/:id', (req: Request, res: Response) => {
    const { id } = req.params;
    const unitTypes = optimizerService.getUnitTypes();
    const unitType = unitTypes.find(ut => ut.id === id);

    if (!unitType) {
      res.status(404).json({
        success: false,
        error: {
          code: 'NOT_FOUND',
          message: `Unit type '${id}' not found`
        }
      });
      return;
    }

    const response: ApiResponse<UnitTypeDefinition> = {
      success: true,
      data: unitType,
      meta: {
        executionTime: 0,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    res.json(response);
  });

  /**
   * GET /api/v1/libraries/unit-types/category/:category
   * Get unit types by category
   */
  router.get('/unit-types/category/:category', (req: Request, res: Response) => {
    const { category } = req.params;
    const unitTypes = optimizerService.getUnitTypes();
    const filtered = unitTypes.filter(ut => ut.category === category);

    const response: ApiResponse<UnitTypeDefinition[]> = {
      success: true,
      data: filtered,
      meta: {
        executionTime: 0,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    res.json(response);
  });

  /**
   * POST /api/v1/libraries/extensions
   * Load a schema extension
   */
  router.post('/extensions', asyncHandler(async (req: Request, res: Response) => {
    const { name, extension } = req.body;

    if (!name || typeof name !== 'string') {
      throw new ValidationError('Extension name is required');
    }

    if (!extension || typeof extension !== 'object') {
      throw new ValidationError('Extension data is required');
    }

    logger.info('Loading schema extension', { name });

    await optimizerService.loadExtension(name, JSON.stringify(extension));

    const typeCounts = optimizerService.getTypeCounts();

    const response: ApiResponse<{
      name: string;
      loaded: boolean;
      counts: Record<string, number>;
    }> = {
      success: true,
      data: {
        name,
        loaded: true,
        counts: typeCounts
      },
      meta: {
        executionTime: 0,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    logger.info('Schema extension loaded', { name, typeCounts });

    res.json(response);
  }));

  /**
   * GET /api/v1/libraries/search
   * Search types by query
   */
  router.get('/search', (req: Request, res: Response) => {
    const { q, type } = req.query;

    if (!q || typeof q !== 'string') {
      res.status(400).json({
        success: false,
        error: {
          code: 'VALIDATION_ERROR',
          message: 'Search query (q) is required'
        }
      });
      return;
    }

    const query = q.toLowerCase();
    const results: { coreTypes?: CoreTypeDefinition[]; unitTypes?: UnitTypeDefinition[] } = {};

    if (!type || type === 'core') {
      const coreTypes = optimizerService.getCoreTypes();
      results.coreTypes = coreTypes.filter(ct =>
        ct.id.toLowerCase().includes(query) ||
        ct.name.toLowerCase().includes(query) ||
        ct.category.toLowerCase().includes(query)
      );
    }

    if (!type || type === 'unit') {
      const unitTypes = optimizerService.getUnitTypes();
      results.unitTypes = unitTypes.filter(ut =>
        ut.id.toLowerCase().includes(query) ||
        ut.name.toLowerCase().includes(query) ||
        ut.category.toLowerCase().includes(query)
      );
    }

    const response: ApiResponse<typeof results> = {
      success: true,
      data: results,
      meta: {
        executionTime: 0,
        version: '1.0.0',
        timestamp: new Date().toISOString()
      }
    };

    res.json(response);
  });

  return router;
}
