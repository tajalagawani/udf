/**
 * State Management for Urban Optimizer Viewer
 *
 * Manages application state with undo/redo support
 */

import {
  AppState,
  InteractionMode,
  TransformMode,
  ParcelObject,
  BuildingObject,
} from '../types';

type StateListener = (state: AppState) => void;

interface StateAction {
  type: string;
  payload: unknown;
  timestamp: number;
}

export class StateManager {
  private state: AppState;
  private listeners: Set<StateListener> = new Set();
  private undoStack: StateAction[] = [];
  private redoStack: StateAction[] = [];
  private maxHistorySize = 50;

  constructor() {
    this.state = this.createInitialState();
  }

  private createInitialState(): AppState {
    return {
      scene: {
        parcels: new Map(),
        buildings: new Map(),
        selectedObjectId: null,
        hoveredObjectId: null,
        drawingVertices: [],
      },
      optimization: {
        isOptimizing: false,
        lastResult: null,
        pendingRequest: null,
        requestCount: 0,
      },
      controls: {
        mode: 'select',
        transformMode: 'translate',
        snapToGrid: true,
        gridSize: 1,
        showConstraints: true,
      },
      ui: {
        showMetrics: true,
        showDimensions: true,
        showGrid: true,
        showOptimizing: false,
      },
    };
  }

  getState(): AppState {
    return this.state;
  }

  // ============= Scene State =============

  setSelectedObject(objectId: string | null): void {
    this.state.scene.selectedObjectId = objectId;
    this.notify();
  }

  setHoveredObject(objectId: string | null): void {
    this.state.scene.hoveredObjectId = objectId;
    this.notify();
  }

  addParcel(parcel: ParcelObject): void {
    this.pushUndo({ type: 'ADD_PARCEL', payload: parcel.id, timestamp: Date.now() });
    this.state.scene.parcels.set(parcel.id, parcel);
    this.notify();
  }

  updateParcel(parcelId: string, updates: Partial<ParcelObject>): void {
    const parcel = this.state.scene.parcels.get(parcelId);
    if (parcel) {
      Object.assign(parcel, updates);
      this.notify();
    }
  }

  removeParcel(parcelId: string): void {
    this.state.scene.parcels.delete(parcelId);
    if (this.state.scene.selectedObjectId === parcelId) {
      this.state.scene.selectedObjectId = null;
    }
    this.notify();
  }

  addBuilding(building: BuildingObject): void {
    this.state.scene.buildings.set(building.id, building);
    this.notify();
  }

  updateBuilding(buildingId: string, updates: Partial<BuildingObject>): void {
    const building = this.state.scene.buildings.get(buildingId);
    if (building) {
      Object.assign(building, updates);
      this.notify();
    }
  }

  clearBuildings(): void {
    this.state.scene.buildings.clear();
    this.notify();
  }

  addDrawingVertex(vertex: THREE.Vector3): void {
    this.state.scene.drawingVertices.push(vertex);
    this.notify();
  }

  clearDrawingVertices(): void {
    this.state.scene.drawingVertices = [];
    this.notify();
  }

  // ============= Optimization State =============

  setOptimizing(isOptimizing: boolean): void {
    this.state.optimization.isOptimizing = isOptimizing;
    this.state.ui.showOptimizing = isOptimizing;
    this.notify();
  }

  setOptimizationResult(result: import('../types').OptimizationResult | null): void {
    this.state.optimization.lastResult = result;
    this.state.optimization.requestCount++;
    this.notify();
  }

  setPendingRequest(controller: AbortController | null): void {
    // Cancel previous request if exists
    if (this.state.optimization.pendingRequest) {
      this.state.optimization.pendingRequest.abort();
    }
    this.state.optimization.pendingRequest = controller;
  }

  // ============= Controls State =============

  setMode(mode: InteractionMode): void {
    this.state.controls.mode = mode;
    this.notify();
  }

  setTransformMode(mode: TransformMode): void {
    this.state.controls.transformMode = mode;
    this.notify();
  }

  setSnapToGrid(enabled: boolean): void {
    this.state.controls.snapToGrid = enabled;
    this.notify();
  }

  setGridSize(size: number): void {
    this.state.controls.gridSize = size;
    this.notify();
  }

  // ============= UI State =============

  setShowMetrics(show: boolean): void {
    this.state.ui.showMetrics = show;
    this.notify();
  }

  setShowDimensions(show: boolean): void {
    this.state.ui.showDimensions = show;
    this.notify();
  }

  setShowGrid(show: boolean): void {
    this.state.ui.showGrid = show;
    this.notify();
  }

  // ============= Undo/Redo =============

  private pushUndo(action: StateAction): void {
    this.undoStack.push(action);
    if (this.undoStack.length > this.maxHistorySize) {
      this.undoStack.shift();
    }
    this.redoStack = [];
  }

  canUndo(): boolean {
    return this.undoStack.length > 0;
  }

  canRedo(): boolean {
    return this.redoStack.length > 0;
  }

  undo(): void {
    const action = this.undoStack.pop();
    if (action) {
      this.redoStack.push(action);
      // Implement undo logic based on action type
      this.notify();
    }
  }

  redo(): void {
    const action = this.redoStack.pop();
    if (action) {
      this.undoStack.push(action);
      // Implement redo logic based on action type
      this.notify();
    }
  }

  // ============= Listeners =============

  subscribe(listener: StateListener): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  private notify(): void {
    this.listeners.forEach((listener) => listener(this.state));
  }
}

// Singleton instance
export const stateManager = new StateManager();
