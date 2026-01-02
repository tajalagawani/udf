/**
 * Optimizer Service
 *
 * Manages WASM module loading and optimization orchestration.
 * NO MOCK DATA - Real WASM only.
 */

import { logger } from '../utils/logger';
import {
  SiteInput,
  OptimizationResult,
  SiteAnalysis,
  CoreTypeDefinition,
  UnitTypeDefinition,
} from '../types';
import * as path from 'path';
import * as fs from 'fs';

// WASM module interface
interface UrbanOptimizerWasm {
  load_core_types(json: string): number;
  load_unit_types(json: string): number;
  load_materials(json: string): number;
  load_assemblies(json: string): number;
  load_templates(json: string): number;
  load_extension(name: string, json: string): void;
  get_type_counts(): string;
  get_core_types(): string;
  get_unit_types(): string;
  get_templates(): string;
  optimize(input: string): string;
  analyze(polygon: string): string;
  is_ready(): boolean;
}

export interface OptimizerConfig {
  maxConfigurations?: number;
  topN?: number;
  weights?: {
    density?: number;
    efficiency?: number;
    daylight?: number;
    views?: number;
    circulation?: number;
    cost?: number;
  };
}

export class OptimizerService {
  private optimizer: UrbanOptimizerWasm | null = null;
  private initialized = false;

  constructor() {}

  /**
   * Initialize the optimizer service
   */
  async initialize(): Promise<void> {
    if (this.initialized) {
      return;
    }

    try {
      logger.info('Initializing optimizer service...');

      // Load real WASM module - NO FALLBACK
      await this.loadWasmModule();

      // Load type libraries
      await this.loadLibraries();

      this.initialized = true;
      logger.info('Optimizer service initialized successfully');
    } catch (error) {
      logger.error('Failed to initialize optimizer service', error);
      throw error;
    }
  }

  /**
   * Load WASM module - NO MOCK FALLBACK
   */
  private async loadWasmModule(): Promise<void> {
    const wasmDir = path.join(__dirname, '../../wasm');
    const wasmPath = path.join(wasmDir, 'urban_optimizer_bg.wasm');

    if (!fs.existsSync(wasmPath)) {
      throw new Error(`WASM file not found: ${wasmPath}. Run ./scripts/build.sh first.`);
    }

    logger.info('Loading WASM module...');

    // NodeJS WASM module auto-initializes on require
    // eslint-disable-next-line @typescript-eslint/no-var-requires
    const wasmModule = require(path.join(wasmDir, 'urban_optimizer.js'));

    // Create optimizer instance
    this.optimizer = new wasmModule.UrbanOptimizer();

    logger.info('WASM module loaded successfully');
  }

  /**
   * Load type libraries
   */
  private async loadLibraries(): Promise<void> {
    const dataDir = path.join(__dirname, '../../data');

    // Load core types
    const coreTypesPath = path.join(dataDir, 'core-types.json');
    if (fs.existsSync(coreTypesPath)) {
      const coreTypes = fs.readFileSync(coreTypesPath, 'utf-8');
      const count = this.optimizer?.load_core_types(coreTypes);
      logger.info(`Loaded ${count} core types`);
    } else {
      throw new Error(`Core types file not found: ${coreTypesPath}`);
    }

    // Load unit types
    const unitTypesPath = path.join(dataDir, 'unit-types.json');
    if (fs.existsSync(unitTypesPath)) {
      const unitTypes = fs.readFileSync(unitTypesPath, 'utf-8');
      const count = this.optimizer?.load_unit_types(unitTypes);
      logger.info(`Loaded ${count} unit types`);
    } else {
      throw new Error(`Unit types file not found: ${unitTypesPath}`);
    }

    // Load building templates
    await this.loadTemplates(dataDir);
  }

  /**
   * Load all building templates from the templates directory
   */
  private async loadTemplates(dataDir: string): Promise<void> {
    const templatesDir = path.join(dataDir, 'building-templates');

    if (!fs.existsSync(templatesDir)) {
      logger.warn(`Templates directory not found: ${templatesDir}`);
      return;
    }

    let totalTemplates = 0;
    const categories = ['garden', 'wrap', 'podium', 'tower'];

    for (const category of categories) {
      const categoryDir = path.join(templatesDir, category);
      if (!fs.existsSync(categoryDir)) {
        continue;
      }

      const files = fs.readdirSync(categoryDir).filter((f) => f.endsWith('.json'));

      for (const file of files) {
        try {
          const templatePath = path.join(categoryDir, file);
          const templateJson = fs.readFileSync(templatePath, 'utf-8');
          const count = this.optimizer?.load_templates(templateJson);
          totalTemplates += count || 0;
        } catch (error) {
          logger.warn(`Failed to load template ${file}: ${error}`);
        }
      }
    }

    // Also load any templates in the root of building-templates
    const rootFiles = fs.readdirSync(templatesDir).filter((f) => f.endsWith('.json'));
    for (const file of rootFiles) {
      try {
        const templatePath = path.join(templatesDir, file);
        const templateJson = fs.readFileSync(templatePath, 'utf-8');
        const count = this.optimizer?.load_templates(templateJson);
        totalTemplates += count || 0;
      } catch (error) {
        logger.warn(`Failed to load template ${file}: ${error}`);
      }
    }

    logger.info(`Loaded ${totalTemplates} building templates`);
  }

  /**
   * Optimize a site - REAL WASM ONLY
   */
  async optimize(input: SiteInput): Promise<OptimizationResult> {
    if (!this.initialized) {
      await this.initialize();
    }

    const inputJson = JSON.stringify(input);
    logger.info('Calling WASM optimize...');

    try {
      const resultJson = this.optimizer!.optimize(inputJson);
      logger.info('WASM optimize completed');
      return JSON.parse(resultJson);
    } catch (error: unknown) {
      const errorMsg = error instanceof Error ? error.message : String(error);
      logger.error(`WASM optimization failed: ${errorMsg}`);
      throw new Error(`Optimization failed: ${errorMsg}`);
    }
  }

  /**
   * Analyze a site - REAL WASM ONLY
   */
  async analyze(polygon: [number, number][]): Promise<SiteAnalysis> {
    if (!this.initialized) {
      await this.initialize();
    }

    const polygonJson = JSON.stringify(polygon);

    try {
      const resultJson = this.optimizer!.analyze(polygonJson);
      return JSON.parse(resultJson);
    } catch (error: unknown) {
      const errorMsg = error instanceof Error ? error.message : String(error);
      logger.error(`WASM analysis failed: ${errorMsg}`);
      throw new Error(`Analysis failed: ${errorMsg}`);
    }
  }

  /**
   * Get type counts
   */
  getTypeCounts(): Record<string, number> {
    const countsJson = this.optimizer?.get_type_counts() || '{}';
    return JSON.parse(countsJson);
  }

  /**
   * Get core types
   */
  getCoreTypes(): CoreTypeDefinition[] {
    const typesJson = this.optimizer?.get_core_types() || '[]';
    return JSON.parse(typesJson);
  }

  /**
   * Get unit types
   */
  getUnitTypes(): UnitTypeDefinition[] {
    const typesJson = this.optimizer?.get_unit_types() || '[]';
    return JSON.parse(typesJson);
  }

  /**
   * Get building templates
   */
  getTemplates(): unknown[] {
    const templatesJson = this.optimizer?.get_templates() || '[]';
    return JSON.parse(templatesJson);
  }

  /**
   * Load schema extension
   */
  async loadExtension(name: string, extensionJson: string): Promise<void> {
    this.optimizer?.load_extension(name, extensionJson);
  }

  /**
   * Check if optimizer is ready
   */
  isReady(): boolean {
    return this.initialized && (this.optimizer?.is_ready() ?? false);
  }
}
