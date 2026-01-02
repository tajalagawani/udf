/**
 * Optimizer Service Tests
 */

import { OptimizerService } from '../src/services/optimizer.service';
import { SiteInput } from '../src/types';

describe('OptimizerService', () => {
  let optimizerService: OptimizerService;

  beforeAll(async () => {
    optimizerService = new OptimizerService();
    await optimizerService.initialize();
  });

  describe('initialization', () => {
    it('should initialize successfully', () => {
      expect(optimizerService.isReady()).toBe(true);
    });

    it('should load core types', () => {
      const types = optimizerService.getCoreTypes();
      expect(Array.isArray(types)).toBe(true);
    });

    it('should load unit types', () => {
      const types = optimizerService.getUnitTypes();
      expect(Array.isArray(types)).toBe(true);
    });
  });

  describe('site analysis', () => {
    it('should analyze a rectangular site', async () => {
      const polygon: [number, number][] = [
        [0, 0],
        [50, 0],
        [50, 40],
        [0, 40]
      ];

      const analysis = await optimizerService.analyze(polygon);

      expect(analysis.area).toBe(2000);
      expect(analysis.typology).toBeDefined();
      expect(analysis.edges.length).toBe(4);
      expect(analysis.compatibleBuildings.length).toBeGreaterThan(0);
    });

    it('should analyze an L-shaped site', async () => {
      const polygon: [number, number][] = [
        [0, 0],
        [60, 0],
        [60, 30],
        [30, 30],
        [30, 50],
        [0, 50]
      ];

      const analysis = await optimizerService.analyze(polygon);

      expect(analysis.area).toBeGreaterThan(0);
      expect(analysis.edges.length).toBe(6);
    });

    it('should calculate correct area for triangle', async () => {
      const polygon: [number, number][] = [
        [0, 0],
        [10, 0],
        [5, 10]
      ];

      const analysis = await optimizerService.analyze(polygon);

      // Triangle area = 0.5 * base * height = 0.5 * 10 * 10 = 50
      expect(analysis.area).toBe(50);
    });
  });

  describe('optimization', () => {
    it('should optimize a simple rectangular site', async () => {
      const input: SiteInput = {
        polygon: [
          [0, 0],
          [60, 0],
          [60, 45],
          [0, 45]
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
      };

      const result = await optimizerService.optimize(input);

      expect(result.version).toBe('2.0.0');
      expect(result.metadata).toBeDefined();
      expect(result.parcels.length).toBeGreaterThan(0);
      expect(result.buildings.length).toBeGreaterThan(0);
      expect(result.summary).toBeDefined();
      expect(result.summary.metrics.totalUnits).toBeGreaterThan(0);
    });

    it('should respect FAR constraints', async () => {
      const input: SiteInput = {
        polygon: [
          [0, 0],
          [50, 0],
          [50, 40],
          [0, 40]
        ],
        constraints: {
          zoning: {
            code: 'R-3',
            maxHeight: 15,
            maxFloors: 5,
            maxFAR: 2.0,
            maxSCR: 0.5
          }
        }
      };

      const result = await optimizerService.optimize(input);
      const area = 50 * 40; // 2000 sqm
      const maxGFA = area * 2.0; // 4000 sqm max

      expect(result.summary.metrics.far).toBeLessThanOrEqual(2.0);
    });

    it('should generate valid unit counts', async () => {
      const input: SiteInput = {
        polygon: [
          [0, 0],
          [80, 0],
          [80, 60],
          [0, 60]
        ],
        constraints: {
          zoning: {
            code: 'R-6',
            maxHeight: 40,
            maxFloors: 12,
            maxFAR: 5.0,
            maxSCR: 0.7
          }
        }
      };

      const result = await optimizerService.optimize(input);

      expect(result.summary.metrics.totalUnits).toBeGreaterThan(0);
      expect(result.summary.unitMix).toBeDefined();

      // Sum of unit mix should roughly equal total units
      const mixTotal = Object.values(result.summary.unitMix).reduce((a, b) => a + b, 0);
      expect(mixTotal).toBeCloseTo(result.summary.metrics.totalUnits, -1);
    });
  });

  describe('type counts', () => {
    it('should return valid type counts', () => {
      const counts = optimizerService.getTypeCounts();

      expect(counts).toBeDefined();
      expect(typeof counts.coreTypes).toBe('number');
      expect(typeof counts.unitTypes).toBe('number');
    });
  });
});

describe('Polygon Area Calculations', () => {
  let optimizerService: OptimizerService;

  beforeAll(async () => {
    optimizerService = new OptimizerService();
    await optimizerService.initialize();
  });

  it('should calculate square area correctly', async () => {
    const polygon: [number, number][] = [
      [0, 0],
      [10, 0],
      [10, 10],
      [0, 10]
    ];
    const analysis = await optimizerService.analyze(polygon);
    expect(analysis.area).toBe(100);
  });

  it('should calculate irregular polygon area', async () => {
    // Pentagon-like shape
    const polygon: [number, number][] = [
      [0, 0],
      [20, 0],
      [25, 15],
      [10, 25],
      [-5, 15]
    ];
    const analysis = await optimizerService.analyze(polygon);
    expect(analysis.area).toBeGreaterThan(0);
  });
});
