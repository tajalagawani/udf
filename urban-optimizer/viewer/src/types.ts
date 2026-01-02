/**
 * Type definitions for Urban Optimizer 3D Viewer
 */

import * as THREE from 'three';

// ============= API Types =============

export interface SiteInput {
  polygon: [number, number][];
  constraints?: Constraints;
}

export interface Constraints {
  zoning?: {
    maxHeight: number;
    maxFloors: number;
    maxFAR: number;
    maxSCR: number;
  };
  setbacks?: {
    front: number;
    rear: number;
    side: number;
    corner: number;
  };
}

export interface OptimizationResult {
  version: string;
  parcels: ParcelResult[];
  buildings: BuildingResult[];
  cores: CoreResult[];
  summary: Summary;
}

export interface ParcelResult {
  id: string;
  typology: string;
  geometry: { coordinates: [number, number][][] };
  metrics: {
    area: number;
    scr: number;
    far: number;
    openSpace: number;
  };
}

export interface BuildingResult {
  id: string;
  typology: string;
  geometry: {
    footprint: { coordinates: [number, number][][] };
    height: number;
    floors: number;
  };
  metrics: {
    gfa: number;
    nfa: number;
    efficiency: number;
    totalUnits: number;
  };
  floors: FloorResult[];
  template?: { id: string; name: string; category: string };
  parking?: { strategy: string; spaces: number };
}

export interface FloorResult {
  level: number;
  floorType: string;
  units: UnitResult[];
}

export interface UnitResult {
  id: string;
  typeId: string;
  position: { x: number; y: number; z: number };
}

export interface CoreResult {
  id: string;
  typeId: string;
  buildingId: string;
  position: { x: number; y: number; z: number };
  rotation: number;
  floors: { start: number; end: number };
}

export interface Summary {
  optimization: {
    inputArea: number;
    configurationsGenerated: number;
    selectedScore: number;
  };
  metrics: {
    totalGFA: number;
    totalNFA: number;
    totalUnits: number;
    parkingSpaces: number;
    efficiency: number;
    far: number;
    scr: number;
  };
  unitMix: Record<string, number>;
}

// ============= Scene Types =============

export type InteractionMode = 'select' | 'draw' | 'edit' | 'analysis';
export type TransformMode = 'translate' | 'rotate' | 'scale';

export interface SceneObject {
  id: string;
  type: 'parcel' | 'building' | 'core' | 'handle';
  mesh: THREE.Mesh | THREE.Group;
  data: Record<string, unknown>;
  selectable: boolean;
  transformable: boolean;
}

export interface ParcelObject extends SceneObject {
  type: 'parcel';
  vertices: THREE.Vector3[];
  edges: THREE.Line[];
  handles: THREE.Mesh[];
}

export interface BuildingObject extends SceneObject {
  type: 'building';
  floors: THREE.Mesh[];
  heightHandle: THREE.Mesh;
  cornerHandles: THREE.Mesh[];
  courtyardHandle?: THREE.Mesh;
}

export interface HandleObject extends SceneObject {
  type: 'handle';
  handleType: 'vertex' | 'edge' | 'height' | 'corner' | 'courtyard' | 'rotation';
  parentId: string;
  index?: number;
}

// ============= State Types =============

export interface AppState {
  scene: SceneState;
  optimization: OptimizationState;
  controls: ControlsState;
  ui: UIState;
}

export interface SceneState {
  parcels: Map<string, ParcelObject>;
  buildings: Map<string, BuildingObject>;
  selectedObjectId: string | null;
  hoveredObjectId: string | null;
  drawingVertices: THREE.Vector3[];
}

export interface OptimizationState {
  isOptimizing: boolean;
  lastResult: OptimizationResult | null;
  pendingRequest: AbortController | null;
  requestCount: number;
}

export interface ControlsState {
  mode: InteractionMode;
  transformMode: TransformMode;
  snapToGrid: boolean;
  gridSize: number;
  showConstraints: boolean;
}

export interface UIState {
  showMetrics: boolean;
  showDimensions: boolean;
  showGrid: boolean;
  showOptimizing: boolean;
}

// ============= Event Types =============

export interface ViewerEventMap {
  'parcel:created': { parcelId: string; polygon: [number, number][] };
  'parcel:updated': { parcelId: string; polygon: [number, number][] };
  'building:selected': { buildingId: string };
  'building:transformed': { buildingId: string; transform: THREE.Matrix4 };
  'optimization:start': void;
  'optimization:complete': { result: OptimizationResult };
  'optimization:error': { error: Error };
  'mode:changed': { mode: InteractionMode };
  'selection:changed': { objectId: string | null };
}

export type ViewerEventHandler<K extends keyof ViewerEventMap> = (
  data: ViewerEventMap[K]
) => void;

// ============= Geometry Types =============

export interface BuildingGeometryOptions {
  footprint: [number, number][];
  floors: number;
  floorHeight: number;
  hasCourtyard: boolean;
  courtyardSize?: number;
}

export interface MaterialPalette {
  building: THREE.Material;
  buildingSelected: THREE.Material;
  buildingHover: THREE.Material;
  floor: THREE.Material;
  core: THREE.Material;
  parcel: THREE.Material;
  parcelOutline: THREE.Material;
  handle: THREE.Material;
  handleHover: THREE.Material;
  ghost: THREE.Material;
  constraint: THREE.Material;
  grid: THREE.Material;
}
