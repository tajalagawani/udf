/**
 * Urban Optimizer 3D Viewer
 *
 * Main entry point - integrates all components
 */

import './styles/main.css';

import { SceneManager } from './core/SceneManager';
import { ControlsManager } from './controls/ControlsManager';
import { UIManager } from './ui/UIManager';
import { OptimizerClient } from './utils/OptimizerClient';
import { BuildingGeometry } from './geometry/BuildingGeometry';
import { stateManager } from './state/StateManager';
import { OptimizationResult, BuildingResult, InteractionMode } from './types';

class UrbanOptimizerViewer {
  private sceneManager: SceneManager;
  private controlsManager: ControlsManager;
  private uiManager: UIManager;
  private optimizerClient: OptimizerClient;

  private activeParcels: Map<string, THREE.Group> = new Map();
  private activeBuildings: Map<string, THREE.Group> = new Map();
  private parcelToBuildings: Map<string, string[]> = new Map(); // Track which buildings belong to which parcel
  private currentOptimizingParcelId: string | null = null;

  constructor() {
    // Initialize canvas
    const canvas = document.getElementById('viewer-canvas') as HTMLCanvasElement;
    if (!canvas) {
      throw new Error('Canvas element not found');
    }

    // Initialize managers
    this.sceneManager = new SceneManager(canvas);
    this.controlsManager = new ControlsManager(this.sceneManager);
    this.uiManager = new UIManager();

    // Initialize optimizer client
    this.optimizerClient = new OptimizerClient({
      baseUrl: this.getApiUrl(),
      debounceMs: 50,
    });

    // Setup event handlers
    this.setupOptimizationHandlers();
    this.setupControlsHandlers();
    this.setupUIHandlers();

    // Start render loop
    this.sceneManager.start(() => this.onRender());

    // Create a simple rectangular demo parcel
    this.createSimpleDemo();

    console.log('Urban Optimizer Viewer initialized - Press P to draw new parcels');
  }

  private getApiUrl(): string {
    // Check for environment variable or use default
    // Use relative path to leverage Vite proxy, or direct API for production
    return (window as any).OPTIMIZER_API_URL || '/api/v1';
  }

  private setupOptimizationHandlers(): void {
    this.optimizerClient.onStart(() => {
      stateManager.setOptimizing(true);
      this.uiManager.showOptimizing();
    });

    this.optimizerClient.onComplete((result) => {
      stateManager.setOptimizing(false);
      stateManager.setOptimizationResult(result);
      this.uiManager.hideOptimizing();
      this.uiManager.updateMetrics(result);
      // Render buildings for the specific parcel that was optimized
      this.renderOptimizationResult(result, this.currentOptimizingParcelId);
    });

    this.optimizerClient.onError((error) => {
      stateManager.setOptimizing(false);
      this.uiManager.hideOptimizing();
      this.uiManager.showNotification(`Optimization failed: ${error.message}`, 'error');
      console.error('Optimization error:', error);
    });
  }

  private setupControlsHandlers(): void {
    // Handle parcel completion
    this.controlsManager.onParcelCompleted((polygon) => {
      const parcelId = `parcel-${Date.now()}`;
      this.addParcel(parcelId, polygon);
      // Reset flag to allow optimization of new parcel
      this._hasOptimized = false;
      this.optimizeParcel(parcelId, polygon);
    });

    // Handle parcel editing - re-optimize when vertices are moved
    this.controlsManager.onParcelEdit((parcelId, polygon) => {
      console.log(`Parcel ${parcelId} edited, re-optimizing...`);
      // Update parcel in activeParcels
      const parcel = this.activeParcels.get(parcelId);
      if (parcel) {
        parcel.userData.polygon = polygon;
      }
      // Re-optimize with new polygon
      this.optimizeParcel(parcelId, polygon);
    });

    // Handle object transformation - just log for now, don't re-optimize
    this.controlsManager.onTransformEnd((object) => {
      console.log('Transform ended:', object.name, object.position.toArray());
      // User can manually trigger re-optimization if needed
    });
  }

  private setupUIHandlers(): void {
    this.uiManager.setupToolbarHandlers({
      onUndo: () => {
        stateManager.undo();
      },
      onRedo: () => {
        stateManager.redo();
      },
      onToggleGrid: (enabled: boolean) => {
        stateManager.setShowGrid(enabled);
        this.sceneManager.setGridVisible(enabled);
      },
      onModeChange: (mode: InteractionMode) => {
        this.controlsManager.setMode(mode);
        this.uiManager.updateMode(mode);
      },
      onTransformModeChange: (mode: 'translate' | 'rotate' | 'scale') => {
        this.controlsManager.setTransformMode(mode);
      },
    });
  }

  private onRender(): void {
    // Update FPS display periodically
    const fps = this.sceneManager.getFps();
    this.uiManager.updateFps(fps);
  }

  /**
   * Add a parcel to the scene
   */
  private addParcel(parcelId: string, polygon: [number, number][]): void {
    // Remove existing parcel if any
    if (this.activeParcels.has(parcelId)) {
      const existing = this.activeParcels.get(parcelId)!;
      this.sceneManager.parcelGroup.remove(existing);
    }

    // Create parcel mesh
    const parcelGroup = BuildingGeometry.createParcel(polygon, {
      fill: this.sceneManager.materials.parcel,
      outline: this.sceneManager.materials.parcelOutline,
    });
    parcelGroup.name = parcelId;
    parcelGroup.userData = {
      type: 'parcel',
      polygon,
    };

    this.sceneManager.parcelGroup.add(parcelGroup);
    this.activeParcels.set(parcelId, parcelGroup);

    // Add to state
    stateManager.addParcel({
      id: parcelId,
      type: 'parcel',
      mesh: parcelGroup,
      data: { polygon },
      selectable: true,
      transformable: true,
      vertices: polygon.map(([x, z]) => new THREE.Vector3(x, 0, z)),
      edges: [],
      handles: [],
    });
  }

  /**
   * Optimize a parcel
   */
  private async optimizeParcel(parcelId: string, polygon: [number, number][]): Promise<void> {
    // Track which parcel is being optimized
    this.currentOptimizingParcelId = parcelId;

    console.log(`Optimizing parcel ${parcelId} with polygon:`, polygon);

    this.optimizerClient.optimizeSite(polygon, {
      zoning: {
        maxHeight: 45,
        maxFloors: 15,
        maxFAR: 5.0,
        maxSCR: 0.65,
      },
      setbacks: {
        front: 3,
        rear: 3,
        side: 3,
        corner: 3,
      },
    });
  }

  /**
   * Render optimization result
   */
  private renderOptimizationResult(result: OptimizationResult, parcelId: string | null): void {
    // Clear existing buildings for this specific parcel only
    if (parcelId) {
      this.clearBuildingsForParcel(parcelId);
    }

    // Get parcel polygon for comparison
    const parcel = parcelId ? this.activeParcels.get(parcelId) : null;
    const parcelPolygon = parcel?.userData.polygon;
    console.log(`=== OPTIMIZATION RESULT for parcel ${parcelId} ===`);
    console.log('Input parcel polygon:', parcelPolygon);

    const buildingIds: string[] = [];

    // Calculate parcel centroid for coordinate transformation
    let parcelCentroid = { x: 0, z: 0 };
    if (parcelPolygon && parcelPolygon.length > 0) {
      const sumX = parcelPolygon.reduce((sum: number, p: [number, number]) => sum + p[0], 0);
      const sumZ = parcelPolygon.reduce((sum: number, p: [number, number]) => sum + p[1], 0);
      parcelCentroid = {
        x: sumX / parcelPolygon.length,
        z: sumZ / parcelPolygon.length
      };
      console.log('Parcel centroid:', parcelCentroid);
    }

    // Create buildings
    result.buildings.forEach((buildingResult) => {
      const footprint = buildingResult.geometry?.footprint?.coordinates?.[0];
      console.log(`Building ${buildingResult.id}:`);
      console.log('  - API footprint (local):', JSON.stringify(footprint));
      console.log('  - Height:', buildingResult.geometry?.height);
      console.log('  - Floors:', buildingResult.geometry?.floors);

      // Create building and position it at parcel centroid
      // API returns footprint centered at (0,0), we position the mesh at parcel center
      this.addBuildingAtPosition(buildingResult, parcelCentroid);
      buildingIds.push(buildingResult.id);
    });

    // Create cores - API returns positions in LOCAL coordinates (like building footprint)
    // We need to transform them to world coordinates using parcel centroid
    result.cores.forEach((coreResult) => {
      // API uses: x = local X, y = local Z (ground plane), z = 0
      // Transform: add centroid offset and swap y/z for Three.js coordinates
      const localX = coreResult.position.x;
      const localZ = coreResult.position.y; // API's y is ground plane Z

      coreResult.position.x = localX + parcelCentroid.x;
      coreResult.position.y = 0; // vertical position (ground level)
      coreResult.position.z = localZ + parcelCentroid.z;

      console.log(`Core ${coreResult.id} position (transformed):`, coreResult.position);

      const coreMesh = BuildingGeometry.createCore(
        coreResult,
        this.sceneManager.materials.core
      );
      this.sceneManager.buildingGroup.add(coreMesh);
    });

    // Track which buildings belong to this parcel
    if (parcelId) {
      this.parcelToBuildings.set(parcelId, buildingIds);
    }
  }

  /**
   * Add a building to the scene
   */
  private addBuilding(buildingResult: BuildingResult): void {
    this.addBuildingAtPosition(buildingResult, { x: 0, z: 0 });
  }

  /**
   * Add a building to the scene at a specific position
   * The building footprint is assumed to be centered at (0,0) and will be positioned at the given offset
   */
  private addBuildingAtPosition(buildingResult: BuildingResult, position: { x: number; z: number }): void {
    const buildingGroup = BuildingGeometry.createBuilding(buildingResult, {
      building: this.sceneManager.materials.building,
      floor: this.sceneManager.materials.floor,
    });

    // Position the building group at the parcel centroid
    buildingGroup.position.set(position.x, 0, position.z);
    console.log(`Building ${buildingResult.id} positioned at:`, position);

    this.sceneManager.buildingGroup.add(buildingGroup);
    this.activeBuildings.set(buildingResult.id, buildingGroup);

    // Add height handle
    const heightHandle = BuildingGeometry.createHeightHandle(buildingGroup);
    this.sceneManager.controlGroup.add(heightHandle);

    // Add to state
    stateManager.addBuilding({
      id: buildingResult.id,
      type: 'building',
      mesh: buildingGroup,
      data: buildingResult as unknown as Record<string, unknown>,
      selectable: true,
      transformable: true,
      floors: [],
      heightHandle,
      cornerHandles: [],
    });
  }

  /**
   * Clear buildings for a specific parcel only
   */
  private clearBuildingsForParcel(parcelId: string): void {
    const buildingIds = this.parcelToBuildings.get(parcelId) || [];

    // Deselect if selected building is being cleared
    this.controlsManager.clearSelection();

    buildingIds.forEach((buildingId) => {
      const building = this.activeBuildings.get(buildingId);
      if (building) {
        this.sceneManager.buildingGroup.remove(building);
        building.traverse((child) => {
          if ((child as THREE.Mesh).geometry) {
            (child as THREE.Mesh).geometry.dispose();
          }
        });
        this.activeBuildings.delete(buildingId);
      }

      // Remove associated handles
      const handleToRemove = this.sceneManager.controlGroup.children.filter(
        (child) => child.userData.type === 'handle' && child.userData.parentId === buildingId
      );
      handleToRemove.forEach((handle) => {
        this.sceneManager.controlGroup.remove(handle);
      });
    });

    // Remove cores (they don't have parcel association yet, so remove all in the parcel area)
    const coresToRemove = this.sceneManager.buildingGroup.children.filter(
      (child) => child.userData.type === 'core'
    );
    coresToRemove.forEach((core) => {
      this.sceneManager.buildingGroup.remove(core);
    });

    this.parcelToBuildings.delete(parcelId);
  }

  /**
   * Clear all buildings from scene
   */
  private _clearBuildings(): void {
    // Deselect before clearing to detach TransformControls
    this.controlsManager.clearSelection();

    // Remove from scene
    while (this.sceneManager.buildingGroup.children.length > 0) {
      const child = this.sceneManager.buildingGroup.children[0];
      this.sceneManager.buildingGroup.remove(child);
      if ((child as THREE.Mesh).geometry) {
        (child as THREE.Mesh).geometry.dispose();
      }
    }

    // Clear control group (handles and TransformControls gizmo children)
    const toRemove = this.sceneManager.controlGroup.children.filter(
      (child) => child.userData.type === 'handle'
    );
    toRemove.forEach((handle) => {
      this.sceneManager.controlGroup.remove(handle);
    });

    this.activeBuildings.clear();
    this.parcelToBuildings.clear();
    stateManager.clearBuildings();
  }

  /**
   * Get parcel polygon for a building
   */
  private _getParcelForBuilding(_buildingId: string): [number, number][] | null {
    // For now, return the first parcel (single parcel mode)
    const firstParcel = this.activeParcels.values().next().value;
    return firstParcel?.userData.polygon || null;
  }

  /**
   * Create a comprehensive demo with multiple parcels
   */
  private async createDemoParcel(): Promise<void> {
    // Demo parcels showcasing different shapes and sizes
    const demoParcels: { id: string; polygon: [number, number][] }[] = [
      // Large rectangular parcel (main site)
      {
        id: 'parcel-main',
        polygon: [
          [-60, -40],
          [0, -40],
          [0, 40],
          [-60, 40],
        ],
      },
      // Medium L-shaped parcel
      {
        id: 'parcel-corner',
        polygon: [
          [20, -40],
          [80, -40],
          [80, 0],
          [50, 0],
          [50, 40],
          [20, 40],
        ],
      },
      // Small square parcel
      {
        id: 'parcel-small',
        polygon: [
          [100, -30],
          [140, -30],
          [140, 10],
          [100, 10],
        ],
      },
      // Triangular parcel
      {
        id: 'parcel-triangle',
        polygon: [
          [100, 30],
          [150, 30],
          [125, 70],
        ],
      },
    ];

    // Add all parcels first
    demoParcels.forEach(({ id, polygon }) => {
      this.addParcel(id, polygon);
    });

    // Focus camera to show all parcels
    this.sceneManager.camera.position.set(150, 200, 150);
    this.sceneManager.controls.target.set(40, 0, 0);
    this.sceneManager.controls.update();

    // Optimize each parcel sequentially to avoid race conditions
    for (const { id, polygon } of demoParcels) {
      await this.optimizeParcelAsync(id, polygon);
      await this.delay(100); // Small delay between optimizations
    }
  }

  private delay(ms: number): Promise<void> {
    return new Promise(resolve => setTimeout(resolve, ms));
  }

  /**
   * Optimize parcel and wait for completion
   */
  private async optimizeParcelAsync(parcelId: string, polygon: [number, number][]): Promise<void> {
    return new Promise((resolve) => {
      this.currentOptimizingParcelId = parcelId;

      console.log(`Optimizing parcel ${parcelId} with polygon:`, polygon);

      // Store original callbacks
      const originalOnComplete = this.optimizerClient['onOptimizationComplete'];
      const originalOnError = this.optimizerClient['onOptimizationError'];

      // Set up temporary callbacks that resolve/reject the promise
      this.optimizerClient.onComplete((result) => {
        stateManager.setOptimizing(false);
        stateManager.setOptimizationResult(result);
        this.uiManager.hideOptimizing();
        this.uiManager.updateMetrics(result);
        this.renderOptimizationResult(result, parcelId);

        // Restore original callbacks
        if (originalOnComplete) {
          this.optimizerClient['onOptimizationComplete'] = originalOnComplete;
        }
        if (originalOnError) {
          this.optimizerClient['onOptimizationError'] = originalOnError;
        }

        resolve();
      });

      this.optimizerClient.onError((error) => {
        stateManager.setOptimizing(false);
        this.uiManager.hideOptimizing();
        console.error('Optimization error:', error);

        // Restore original callbacks
        if (originalOnComplete) {
          this.optimizerClient['onOptimizationComplete'] = originalOnComplete;
        }
        if (originalOnError) {
          this.optimizerClient['onOptimizationError'] = originalOnError;
        }

        resolve(); // Resolve anyway to continue with other parcels
      });

      this.optimizerClient.optimizeSite(polygon, {
        zoning: {
          maxHeight: 45,
          maxFloors: 15,
          maxFAR: 5.0,
          maxSCR: 0.65,
        },
        setbacks: {
          front: 3,
          rear: 3,
          side: 3,
          corner: 3,
        },
      });
    });
  }

  /**
   * Create a simple rectangular demo parcel
   */
  private createSimpleDemo(): void {
    // Simple 60x40 rectangle centered near origin
    const polygon: [number, number][] = [
      [-30, -20],  // bottom-left
      [-30, 20],   // top-left
      [30, 20],    // top-right
      [30, -20],   // bottom-right
    ];

    const parcelId = 'demo-parcel';
    this.addParcel(parcelId, polygon);
    this.optimizeParcel(parcelId, polygon);

    // Position camera to view the parcel
    this.sceneManager.camera.position.set(80, 100, 80);
    this.sceneManager.controls.target.set(0, 0, 0);
    this.sceneManager.controls.update();
  }

  private _hasOptimized = false;

  /**
   * Export scene data
   */
  private _exportScene(): void {
    const state = stateManager.getState();
    const exportData = {
      version: '1.0',
      timestamp: new Date().toISOString(),
      parcels: Array.from(this.activeParcels.entries()).map(([id, group]) => ({
        id,
        polygon: group.userData.polygon,
      })),
      optimizationResult: state.optimization.lastResult,
    };

    this.uiManager.exportToJson(exportData);
  }

  /**
   * Dispose all resources
   */
  public dispose(): void {
    this.optimizerClient.cancelPending();
    this.controlsManager.dispose();
    this.sceneManager.dispose();
    this.uiManager.dispose();
  }
}

// Import THREE for type usage
import * as THREE from 'three';

// Initialize the viewer when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
  (window as any).urbanOptimizer = new UrbanOptimizerViewer();
});

export { UrbanOptimizerViewer };
