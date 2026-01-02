/**
 * Optimizer API Client
 *
 * Handles communication with the Urban Optimizer API
 */

import { SiteInput, OptimizationResult, Constraints } from '../types';

export interface OptimizerClientConfig {
  baseUrl: string;
  timeout: number;
  debounceMs: number;
}

const DEFAULT_CONFIG: OptimizerClientConfig = {
  baseUrl: 'http://localhost:3000/api/v1',
  timeout: 10000,
  debounceMs: 50,
};

export class OptimizerClient {
  private config: OptimizerClientConfig;
  private pendingRequest: AbortController | null = null;
  private debounceTimer: ReturnType<typeof setTimeout> | null = null;

  // Event callbacks
  private onOptimizationStart: (() => void) | null = null;
  private onOptimizationComplete: ((result: OptimizationResult) => void) | null = null;
  private onOptimizationError: ((error: Error) => void) | null = null;

  constructor(config: Partial<OptimizerClientConfig> = {}) {
    this.config = { ...DEFAULT_CONFIG, ...config };
  }

  /**
   * Optimize a site with debouncing
   */
  public optimizeSite(polygon: [number, number][], constraints?: Constraints): void {
    // Clear existing debounce timer
    if (this.debounceTimer) {
      clearTimeout(this.debounceTimer);
    }

    // Debounce the request
    this.debounceTimer = setTimeout(() => {
      this.executeOptimization(polygon, constraints);
    }, this.config.debounceMs);
  }

  /**
   * Execute optimization immediately (no debounce)
   */
  public async optimizeSiteImmediate(
    polygon: [number, number][],
    constraints?: Constraints
  ): Promise<OptimizationResult> {
    // Cancel any pending request
    this.cancelPending();

    const controller = new AbortController();
    this.pendingRequest = controller;

    try {
      this.onOptimizationStart?.();

      const siteInput: SiteInput = {
        polygon,
        constraints,
      };

      console.log('=== SENDING TO API ===');
      console.log('Polygon:', JSON.stringify(polygon));
      console.log('Full request:', JSON.stringify(siteInput, null, 2));

      const response = await fetch(`${this.config.baseUrl}/optimize`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify(siteInput),
        signal: controller.signal,
      });

      if (!response.ok) {
        throw new Error(`Optimization failed: ${response.statusText}`);
      }

      const json = await response.json();
      console.log('=== API RESPONSE ===');
      console.log('Raw response:', JSON.stringify(json, null, 2));
      // API returns {success: true, data: {...}}
      const result: OptimizationResult = json.data || json;
      console.log('Extracted result buildings:', result.buildings?.map(b => ({
        id: b.id,
        footprint: b.geometry?.footprint?.coordinates?.[0]
      })));
      this.onOptimizationComplete?.(result);
      return result;
    } catch (error) {
      if ((error as Error).name === 'AbortError') {
        // Request was cancelled, don't treat as error
        throw error;
      }
      const err = error instanceof Error ? error : new Error(String(error));
      this.onOptimizationError?.(err);
      throw err;
    } finally {
      if (this.pendingRequest === controller) {
        this.pendingRequest = null;
      }
    }
  }

  /**
   * Internal optimization execution
   */
  private async executeOptimization(
    polygon: [number, number][],
    constraints?: Constraints
  ): Promise<void> {
    try {
      await this.optimizeSiteImmediate(polygon, constraints);
    } catch (error) {
      // Errors are handled in optimizeSiteImmediate
      if ((error as Error).name !== 'AbortError') {
        console.error('Optimization error:', error);
      }
    }
  }

  /**
   * Cancel pending optimization request
   */
  public cancelPending(): void {
    if (this.pendingRequest) {
      this.pendingRequest.abort();
      this.pendingRequest = null;
    }
    if (this.debounceTimer) {
      clearTimeout(this.debounceTimer);
      this.debounceTimer = null;
    }
  }

  /**
   * Check if optimization is in progress
   */
  public isOptimizing(): boolean {
    return this.pendingRequest !== null;
  }

  /**
   * Get optimization status
   */
  public async getStatus(): Promise<{ version: string; status: string }> {
    const response = await fetch(`${this.config.baseUrl}/status`, {
      timeout: this.config.timeout,
    } as RequestInit);

    if (!response.ok) {
      throw new Error(`Failed to get status: ${response.statusText}`);
    }

    return response.json();
  }

  /**
   * Get available templates
   */
  public async getTemplates(): Promise<Array<{ id: string; name: string; category: string }>> {
    const response = await fetch(`${this.config.baseUrl}/templates`, {
      timeout: this.config.timeout,
    } as RequestInit);

    if (!response.ok) {
      throw new Error(`Failed to get templates: ${response.statusText}`);
    }

    return response.json();
  }

  /**
   * Set callback for optimization start
   */
  public onStart(callback: () => void): void {
    this.onOptimizationStart = callback;
  }

  /**
   * Set callback for optimization complete
   */
  public onComplete(callback: (result: OptimizationResult) => void): void {
    this.onOptimizationComplete = callback;
  }

  /**
   * Set callback for optimization error
   */
  public onError(callback: (error: Error) => void): void {
    this.onOptimizationError = callback;
  }

  /**
   * Update configuration
   */
  public setConfig(config: Partial<OptimizerClientConfig>): void {
    this.config = { ...this.config, ...config };
  }

  /**
   * Get current configuration
   */
  public getConfig(): OptimizerClientConfig {
    return { ...this.config };
  }
}
