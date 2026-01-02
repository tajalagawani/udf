/**
 * API Routes Tests
 */

import express, { Application } from 'express';
import request from 'supertest';
import { OptimizationRouter } from '../src/routes/optimize';
import { AnalysisRouter } from '../src/routes/analyze';
import { LibraryRouter } from '../src/routes/library';
import { OptimizerService } from '../src/services/optimizer.service';
import { errorHandler } from '../src/middleware/error';

describe('API Routes', () => {
  let app: Application;
  let optimizerService: OptimizerService;

  beforeAll(async () => {
    optimizerService = new OptimizerService();
    await optimizerService.initialize();

    app = express();
    app.use(express.json());
    app.use('/api/v1/optimize', OptimizationRouter(optimizerService));
    app.use('/api/v1/analyze', AnalysisRouter(optimizerService));
    app.use('/api/v1/libraries', LibraryRouter(optimizerService));
    app.use(errorHandler);
  });

  describe('POST /api/v1/optimize', () => {
    it('should optimize a valid site', async () => {
      const response = await request(app)
        .post('/api/v1/optimize')
        .send({
          polygon: [
            [0, 0],
            [50, 0],
            [50, 40],
            [0, 40]
          ],
          constraints: {
            zoning: {
              code: 'R-5',
              maxHeight: 30,
              maxFloors: 10,
              maxFAR: 4.5,
              maxSCR: 0.65
            }
          }
        });

      expect(response.status).toBe(200);
      expect(response.body.success).toBe(true);
      expect(response.body.data).toBeDefined();
      expect(response.body.data.version).toBe('2.0.0');
    });

    it('should reject missing polygon', async () => {
      const response = await request(app)
        .post('/api/v1/optimize')
        .send({});

      expect(response.status).toBe(400);
      expect(response.body.success).toBe(false);
      expect(response.body.error.code).toBe('VALIDATION_ERROR');
    });

    it('should reject polygon with less than 3 vertices', async () => {
      const response = await request(app)
        .post('/api/v1/optimize')
        .send({
          polygon: [[0, 0], [10, 0]]
        });

      expect(response.status).toBe(400);
      expect(response.body.error.message).toContain('at least 3 vertices');
    });

    it('should reject invalid coordinate types', async () => {
      const response = await request(app)
        .post('/api/v1/optimize')
        .send({
          polygon: [['a', 'b'], [10, 0], [10, 10]]
        });

      expect(response.status).toBe(400);
      expect(response.body.error.message).toContain('must be numbers');
    });
  });

  describe('GET /api/v1/optimize/status', () => {
    it('should return optimizer status', async () => {
      const response = await request(app)
        .get('/api/v1/optimize/status');

      expect(response.status).toBe(200);
      expect(response.body.success).toBe(true);
      expect(response.body.data.ready).toBeDefined();
      expect(response.body.data.typeCounts).toBeDefined();
    });
  });

  describe('POST /api/v1/analyze', () => {
    it('should analyze a valid polygon', async () => {
      const response = await request(app)
        .post('/api/v1/analyze')
        .send({
          polygon: [
            [0, 0],
            [50, 0],
            [50, 40],
            [0, 40]
          ]
        });

      expect(response.status).toBe(200);
      expect(response.body.success).toBe(true);
      expect(response.body.data.area).toBe(2000);
      expect(response.body.data.typology).toBeDefined();
    });

    it('should reject missing polygon', async () => {
      const response = await request(app)
        .post('/api/v1/analyze')
        .send({});

      expect(response.status).toBe(400);
      expect(response.body.success).toBe(false);
    });
  });

  describe('POST /api/v1/analyze/batch', () => {
    it('should analyze multiple polygons', async () => {
      const response = await request(app)
        .post('/api/v1/analyze/batch')
        .send({
          polygons: [
            [[0, 0], [30, 0], [30, 20], [0, 20]],
            [[0, 0], [40, 0], [40, 30], [0, 30]]
          ]
        });

      expect(response.status).toBe(200);
      expect(response.body.success).toBe(true);
      expect(response.body.data.length).toBe(2);
    });
  });

  describe('GET /api/v1/libraries', () => {
    it('should return library overview', async () => {
      const response = await request(app)
        .get('/api/v1/libraries');

      expect(response.status).toBe(200);
      expect(response.body.success).toBe(true);
      expect(response.body.data.counts).toBeDefined();
    });
  });

  describe('GET /api/v1/libraries/core-types', () => {
    it('should return core types', async () => {
      const response = await request(app)
        .get('/api/v1/libraries/core-types');

      expect(response.status).toBe(200);
      expect(response.body.success).toBe(true);
      expect(Array.isArray(response.body.data)).toBe(true);
    });
  });

  describe('GET /api/v1/libraries/unit-types', () => {
    it('should return unit types', async () => {
      const response = await request(app)
        .get('/api/v1/libraries/unit-types');

      expect(response.status).toBe(200);
      expect(response.body.success).toBe(true);
      expect(Array.isArray(response.body.data)).toBe(true);
    });
  });

  describe('GET /api/v1/libraries/search', () => {
    it('should search types by query', async () => {
      const response = await request(app)
        .get('/api/v1/libraries/search')
        .query({ q: 'bedroom' });

      expect(response.status).toBe(200);
      expect(response.body.success).toBe(true);
    });

    it('should reject missing query', async () => {
      const response = await request(app)
        .get('/api/v1/libraries/search');

      expect(response.status).toBe(400);
    });
  });
});
