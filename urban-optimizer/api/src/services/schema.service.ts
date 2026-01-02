/**
 * Schema Service
 *
 * Manages dynamic loading and registration of type schemas.
 * Supports extensibility without code changes.
 */

import * as fs from 'fs';
import * as path from 'path';
import { logger } from '../utils/logger';
import {
  CoreTypeDefinition,
  UnitTypeDefinition,
} from '../types';

export interface SchemaExtension {
  name: string;
  version: string;
  description?: string;
  author?: string;
  coreTypes?: CoreTypeDefinition[];
  unitTypes?: UnitTypeDefinition[];
  materials?: unknown[];
  assemblies?: unknown[];
  customCategories?: Record<string, unknown[]>;
}

export class SchemaService {
  private extensions: Map<string, SchemaExtension> = new Map();
  private schemaDir: string;

  constructor(schemaDir?: string) {
    this.schemaDir = schemaDir || path.join(__dirname, '../../schemas');
  }

  /**
   * Load all schemas from directory
   */
  async loadAllSchemas(): Promise<void> {
    if (!fs.existsSync(this.schemaDir)) {
      logger.warn(`Schema directory not found: ${this.schemaDir}`);
      return;
    }

    const files = fs.readdirSync(this.schemaDir);
    for (const file of files) {
      if (file.endsWith('.json')) {
        try {
          const filePath = path.join(this.schemaDir, file);
          await this.loadSchemaFile(filePath);
        } catch (error) {
          logger.error(`Failed to load schema file: ${file}`, error);
        }
      }
    }
  }

  /**
   * Load a schema file
   */
  async loadSchemaFile(filePath: string): Promise<void> {
    const content = fs.readFileSync(filePath, 'utf-8');
    const schema = JSON.parse(content) as SchemaExtension;

    if (!schema.name || !schema.version) {
      throw new Error('Schema must have name and version');
    }

    this.registerExtension(schema);
    logger.info(`Loaded schema: ${schema.name} v${schema.version}`);
  }

  /**
   * Register a schema extension
   */
  registerExtension(extension: SchemaExtension): void {
    this.extensions.set(extension.name, extension);
  }

  /**
   * Load extension from JSON string
   */
  loadExtensionFromJson(name: string, json: string): void {
    const extension = JSON.parse(json) as SchemaExtension;
    extension.name = name;
    this.registerExtension(extension);
  }

  /**
   * Get all registered core types
   */
  getAllCoreTypes(): CoreTypeDefinition[] {
    const types: CoreTypeDefinition[] = [];
    for (const ext of this.extensions.values()) {
      if (ext.coreTypes) {
        types.push(...ext.coreTypes);
      }
    }
    return types;
  }

  /**
   * Get all registered unit types
   */
  getAllUnitTypes(): UnitTypeDefinition[] {
    const types: UnitTypeDefinition[] = [];
    for (const ext of this.extensions.values()) {
      if (ext.unitTypes) {
        types.push(...ext.unitTypes);
      }
    }
    return types;
  }

  /**
   * Get extension by name
   */
  getExtension(name: string): SchemaExtension | undefined {
    return this.extensions.get(name);
  }

  /**
   * List all extensions
   */
  listExtensions(): string[] {
    return Array.from(this.extensions.keys());
  }

  /**
   * Validate an extension
   */
  validateExtension(extension: SchemaExtension): { valid: boolean; errors: string[] } {
    const errors: string[] = [];

    if (!extension.name) {
      errors.push('Extension must have a name');
    }

    if (!extension.version) {
      errors.push('Extension must have a version');
    }

    // Validate core types
    if (extension.coreTypes) {
      for (let i = 0; i < extension.coreTypes.length; i++) {
        const ct = extension.coreTypes[i];
        if (!ct.id) {
          errors.push(`Core type at index ${i} missing 'id'`);
        }
        if (!ct.dimensions) {
          errors.push(`Core type '${ct.id}' missing 'dimensions'`);
        }
      }
    }

    // Validate unit types
    if (extension.unitTypes) {
      for (let i = 0; i < extension.unitTypes.length; i++) {
        const ut = extension.unitTypes[i];
        if (!ut.id) {
          errors.push(`Unit type at index ${i} missing 'id'`);
        }
        if (!ut.dimensions) {
          errors.push(`Unit type '${ut.id}' missing 'dimensions'`);
        }
      }
    }

    return { valid: errors.length === 0, errors };
  }

  /**
   * Create a new extension template
   */
  createExtensionTemplate(name: string, version: string = '1.0.0'): SchemaExtension {
    return {
      name,
      version,
      description: '',
      author: '',
      coreTypes: [],
      unitTypes: [],
      materials: [],
      assemblies: [],
      customCategories: {},
    };
  }

  /**
   * Merge extensions
   */
  mergeExtensions(...extensions: SchemaExtension[]): SchemaExtension {
    const merged = this.createExtensionTemplate('merged', '1.0.0');

    for (const ext of extensions) {
      if (ext.coreTypes) {
        merged.coreTypes!.push(...ext.coreTypes);
      }
      if (ext.unitTypes) {
        merged.unitTypes!.push(...ext.unitTypes);
      }
      if (ext.materials) {
        merged.materials!.push(...ext.materials);
      }
      if (ext.assemblies) {
        merged.assemblies!.push(...ext.assemblies);
      }
      if (ext.customCategories) {
        for (const [key, value] of Object.entries(ext.customCategories)) {
          if (!merged.customCategories![key]) {
            merged.customCategories![key] = [];
          }
          merged.customCategories![key].push(...value);
        }
      }
    }

    return merged;
  }
}
