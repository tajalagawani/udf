/**
 * UI Manager
 *
 * Manages the HTML UI components and updates
 */

import { stateManager } from '../state/StateManager';
import { OptimizationResult, InteractionMode } from '../types';

export class UIManager {
  private elements: {
    gfa: HTMLElement | null;
    units: HTMLElement | null;
    efficiency: HTMLElement | null;
    far: HTMLElement | null;
    scr: HTMLElement | null;
    parking: HTMLElement | null;
    statusMode: HTMLElement | null;
    statusCoords: HTMLElement | null;
    statusFps: HTMLElement | null;
    loadingOverlay: HTMLElement | null;
    optimizingIndicator: HTMLElement | null;
  };

  private toolButtons: Map<string, HTMLElement> = new Map();
  private modeButtons: Map<string, HTMLElement> = new Map();

  constructor() {
    this.elements = {
      gfa: document.getElementById('metric-gfa'),
      units: document.getElementById('metric-units'),
      efficiency: document.getElementById('metric-efficiency'),
      far: document.getElementById('metric-far'),
      scr: document.getElementById('metric-scr'),
      parking: document.getElementById('metric-parking'),
      statusMode: document.getElementById('status-mode'),
      statusCoords: document.getElementById('status-coords'),
      statusFps: document.getElementById('status-fps'),
      loadingOverlay: document.getElementById('loading-overlay'),
      optimizingIndicator: document.getElementById('optimizing-indicator'),
    };

    this.initializeToolButtons();
    this.initializeModeButtons();
    this.setupStateSubscription();

    // Hide loading overlay after initialization
    setTimeout(() => this.hideLoading(), 500);
  }

  private initializeToolButtons(): void {
    // Mode buttons
    ['btn-select', 'btn-draw', 'btn-edit'].forEach((id) => {
      const button = document.getElementById(id);
      if (button) {
        this.modeButtons.set(id.replace('btn-', ''), button);
      }
    });

    // Transform buttons
    ['btn-translate', 'btn-rotate', 'btn-scale'].forEach((id) => {
      const button = document.getElementById(id);
      if (button) {
        this.toolButtons.set(id, button);
      }
    });

    // Other tool buttons
    ['btn-undo', 'btn-redo'].forEach((id) => {
      const button = document.getElementById(id);
      if (button) {
        this.toolButtons.set(id, button);
      }
    });

    // Checkboxes
    ['chk-grid', 'chk-dimensions', 'chk-metrics'].forEach((id) => {
      const checkbox = document.getElementById(id);
      if (checkbox) {
        this.toolButtons.set(id, checkbox);
      }
    });
  }

  private initializeModeButtons(): void {
    // Already handled in initializeToolButtons
  }

  private setupStateSubscription(): void {
    stateManager.subscribe((state) => {
      // Update mode buttons
      this.modeButtons.forEach((button, mode) => {
        button.classList.toggle('active', state.controls.mode === mode);
      });

      // Update optimizing indicator
      if (this.elements.optimizingIndicator) {
        this.elements.optimizingIndicator.classList.toggle(
          'hidden',
          !state.optimization.isOptimizing
        );
      }

      // Update undo/redo button states
      const undoBtn = this.toolButtons.get('btn-undo');
      const redoBtn = this.toolButtons.get('btn-redo');
      if (undoBtn) {
        undoBtn.classList.toggle('disabled', !stateManager.canUndo());
      }
      if (redoBtn) {
        redoBtn.classList.toggle('disabled', !stateManager.canRedo());
      }
    });
  }

  /**
   * Update metrics panel with optimization results
   */
  public updateMetrics(result: OptimizationResult): void {
    const summary = result?.summary;
    const metrics = summary?.metrics;

    if (!metrics) {
      console.warn('No metrics in optimization result');
      return;
    }

    // API returns totalGfa (lowercase), handle both cases
    const totalGfa = (metrics as any).totalGfa ?? metrics.totalGFA ?? 0;

    if (this.elements.gfa) {
      this.elements.gfa.textContent = this.formatNumber(totalGfa) + ' m²';
    }
    if (this.elements.units) {
      this.elements.units.textContent = (metrics.totalUnits ?? 0).toString();
    }
    if (this.elements.efficiency) {
      this.elements.efficiency.textContent = `${((metrics.efficiency ?? 0) * 100).toFixed(1)}%`;
    }
    if (this.elements.far) {
      this.elements.far.textContent = (metrics.far ?? 0).toFixed(2);
    }
    if (this.elements.scr) {
      this.elements.scr.textContent = `${((metrics.scr ?? 0) * 100).toFixed(1)}%`;
    }
    if (this.elements.parking) {
      this.elements.parking.textContent = (metrics.parkingSpaces ?? 0).toString();
    }

    // Update floors count
    const floorsEl = document.getElementById('metric-floors');
    if (floorsEl && result.buildings?.length > 0) {
      const maxFloors = Math.max(...result.buildings.map(b => b.geometry?.floors ?? 0));
      floorsEl.textContent = maxFloors.toString();
    }

    // Update unit mix
    this.updateUnitMix(summary?.unitMix);

    // Update site area
    const areaEl = document.getElementById('metric-area');
    if (areaEl && summary?.optimization) {
      areaEl.textContent = this.formatNumber(summary.optimization.inputArea) + ' m²';
    }
  }

  /**
   * Update unit mix display
   */
  private updateUnitMix(unitMix: Record<string, number> | undefined): void {
    const container = document.getElementById('unit-mix-container');
    if (!container || !unitMix) return;

    container.innerHTML = '';

    const entries = Object.entries(unitMix).sort((a, b) => {
      const order = ['studio', '1BR', '2BR', '3BR', '4BR'];
      return order.indexOf(a[0]) - order.indexOf(b[0]);
    });

    entries.forEach(([type, count]) => {
      const row = document.createElement('div');
      row.className = 'metric-row';
      row.innerHTML = `
        <span class="metric-label">${type}</span>
        <span class="metric-value">${count}</span>
      `;
      container.appendChild(row);
    });
  }

  /**
   * Update coordinates display
   */
  public updateCoordinates(x: number, z: number): void {
    if (this.elements.statusCoords) {
      this.elements.statusCoords.textContent = `X: ${x.toFixed(1)} Z: ${z.toFixed(1)}`;
    }
  }

  /**
   * Update FPS display
   */
  public updateFps(fps: number): void {
    if (this.elements.statusFps) {
      this.elements.statusFps.textContent = `${fps} FPS`;
    }
  }

  /**
   * Update mode display
   */
  public updateMode(mode: InteractionMode): void {
    if (this.elements.statusMode) {
      const modeNames: Record<InteractionMode, string> = {
        select: 'Select Mode',
        draw: 'Draw Parcel',
        edit: 'Edit Building',
        analysis: 'Analysis View',
      };
      this.elements.statusMode.textContent = modeNames[mode];
    }
  }

  /**
   * Show loading overlay
   */
  public showLoading(): void {
    if (this.elements.loadingOverlay) {
      this.elements.loadingOverlay.classList.remove('hidden');
    }
  }

  /**
   * Hide loading overlay
   */
  public hideLoading(): void {
    if (this.elements.loadingOverlay) {
      this.elements.loadingOverlay.classList.add('hidden');
    }
  }

  /**
   * Show optimizing indicator
   */
  public showOptimizing(): void {
    if (this.elements.optimizingIndicator) {
      this.elements.optimizingIndicator.classList.remove('hidden');
    }
  }

  /**
   * Hide optimizing indicator
   */
  public hideOptimizing(): void {
    if (this.elements.optimizingIndicator) {
      this.elements.optimizingIndicator.classList.add('hidden');
    }
  }

  /**
   * Show notification toast
   */
  public showNotification(message: string, type: 'info' | 'success' | 'warning' | 'error' = 'info'): void {
    const toast = document.createElement('div');
    toast.className = `notification notification-${type}`;
    toast.textContent = message;
    toast.style.cssText = `
      position: fixed;
      bottom: 80px;
      left: 50%;
      transform: translateX(-50%);
      background: ${this.getNotificationColor(type)};
      color: white;
      padding: 12px 24px;
      border-radius: 8px;
      font-size: 14px;
      z-index: 1000;
      animation: fadeInUp 0.3s ease;
    `;

    document.body.appendChild(toast);

    setTimeout(() => {
      toast.style.animation = 'fadeOut 0.3s ease';
      setTimeout(() => toast.remove(), 300);
    }, 3000);
  }

  private getNotificationColor(type: string): string {
    switch (type) {
      case 'success':
        return '#10b981';
      case 'warning':
        return '#f59e0b';
      case 'error':
        return '#ef4444';
      default:
        return '#3b82f6';
    }
  }

  /**
   * Setup toolbar button handlers
   */
  public setupToolbarHandlers(handlers: {
    onUndo?: () => void;
    onRedo?: () => void;
    onToggleGrid?: (enabled: boolean) => void;
    onModeChange?: (mode: InteractionMode) => void;
    onTransformModeChange?: (mode: 'translate' | 'rotate' | 'scale') => void;
  }): void {
    // Undo button
    const undoBtn = this.toolButtons.get('btn-undo');
    if (undoBtn && handlers.onUndo) {
      undoBtn.addEventListener('click', handlers.onUndo);
    }

    // Redo button
    const redoBtn = this.toolButtons.get('btn-redo');
    if (redoBtn && handlers.onRedo) {
      redoBtn.addEventListener('click', handlers.onRedo);
    }

    // Transform mode buttons
    const translateBtn = this.toolButtons.get('btn-translate');
    const rotateBtn = this.toolButtons.get('btn-rotate');
    const scaleBtn = this.toolButtons.get('btn-scale');

    if (handlers.onTransformModeChange) {
      if (translateBtn) {
        translateBtn.addEventListener('click', () => {
          this.setActiveTransformButton('btn-translate');
          handlers.onTransformModeChange?.('translate');
        });
      }
      if (rotateBtn) {
        rotateBtn.addEventListener('click', () => {
          this.setActiveTransformButton('btn-rotate');
          handlers.onTransformModeChange?.('rotate');
        });
      }
      if (scaleBtn) {
        scaleBtn.addEventListener('click', () => {
          this.setActiveTransformButton('btn-scale');
          handlers.onTransformModeChange?.('scale');
        });
      }
    }

    // Grid checkbox
    const gridChk = this.toolButtons.get('chk-grid') as HTMLInputElement;
    if (gridChk && handlers.onToggleGrid) {
      gridChk.addEventListener('change', () => {
        handlers.onToggleGrid?.(gridChk.checked);
      });
    }

    // Mode buttons
    if (handlers.onModeChange) {
      this.modeButtons.forEach((button, mode) => {
        button.addEventListener('click', () => {
          this.setActiveModeButton(mode);
          handlers.onModeChange?.(mode as InteractionMode);
        });
      });
    }
  }

  private setActiveModeButton(activeMode: string): void {
    this.modeButtons.forEach((button, mode) => {
      button.classList.toggle('active', mode === activeMode);
    });
  }

  private setActiveTransformButton(activeId: string): void {
    ['btn-translate', 'btn-rotate', 'btn-scale'].forEach((id) => {
      const btn = this.toolButtons.get(id);
      if (btn) {
        btn.classList.toggle('active', id === activeId);
      }
    });
  }

  /**
   * Format large numbers
   */
  private formatNumber(value: number | undefined | null): string {
    if (value == null) return '0';
    if (value >= 1000000) {
      return `${(value / 1000000).toFixed(2)}M`;
    } else if (value >= 1000) {
      return `${(value / 1000).toFixed(1)}K`;
    }
    return value.toFixed(0);
  }

  /**
   * Export scene as JSON
   */
  public exportToJson(data: object): void {
    const json = JSON.stringify(data, null, 2);
    const blob = new Blob([json], { type: 'application/json' });
    const url = URL.createObjectURL(blob);

    const a = document.createElement('a');
    a.href = url;
    a.download = `urban-optimizer-export-${Date.now()}.json`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);

    this.showNotification('Scene exported successfully', 'success');
  }

  /**
   * Dispose resources
   */
  public dispose(): void {
    this.toolButtons.clear();
    this.modeButtons.clear();
  }
}
