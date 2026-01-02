/**
 * TypeScript Type Definitions for Urban Optimizer
 *
 * Generated from UDF Schema v2.0.0
 */

// ============= Input Types =============

export interface SiteInput {
  polygon: [number, number][];
  constraints?: Constraints;
  preferences?: Preferences;
  context?: SiteContext;
}

export interface Constraints {
  zoning?: Zoning;
  setbacks?: Setbacks;
  easements?: Easement[];
  viewCorridors?: ViewCorridor[];
  shadowLimits?: ShadowLimits;
}

export interface Zoning {
  code: string;
  description?: string;
  maxHeight: number;
  maxFloors: number;
  maxFAR: number;
  maxSCR: number;
  minOpenSpace?: number;
}

export interface Setbacks {
  front: number;
  rear: number;
  side: number;
  corner: number;
}

export interface Easement {
  type: string;
  width: number;
  location: {
    side: number;
    offset: number;
  };
}

export interface ViewCorridor {
  direction: number;
  width: number;
  protected: boolean;
}

export interface ShadowLimits {
  maxNewShadow: number;
  protectedHours: [number, number];
  season: string;
}

export interface Preferences {
  targetDensity?: 'low' | 'medium' | 'high';
  priorityMetrics?: Record<string, number>;
  unitMixTarget?: Record<string, number>;
  amenityRequirements?: Record<string, boolean>;
}

export interface SiteContext {
  location?: Location;
  streets?: Street[];
  transit?: TransitInfo;
  views?: ViewOpportunity[];
  solar?: SolarInfo;
}

export interface Location {
  city: string;
  country: string;
  coordinates?: {
    latitude: number;
    longitude: number;
  };
}

export interface Street {
  side: number;
  name?: string;
  type: string;
  width: number;
}

export interface TransitInfo {
  nearestStation?: {
    type: string;
    name: string;
    distance: number;
  };
  busStops?: Array<{
    lines: string[];
    distance: number;
  }>;
}

export interface ViewOpportunity {
  direction: number;
  quality: string;
  value: number;
  angle: number;
}

export interface SolarInfo {
  optimalOrientation: number;
  annualRadiation: number;
  rooftopPotential: number;
}

// ============= Output Types =============

export interface OptimizationResult {
  version: string;
  metadata: Metadata;
  parcels: ParcelResult[];
  buildings: BuildingResult[];
  cores: CoreResult[];
  summary: Summary;
}

export interface Metadata {
  name: string;
  created: string;
  projectId: string;
  generator: {
    name: string;
    version: string;
    timestamp: string;
  };
}

export interface ParcelResult {
  id: string;
  typology: ParcelTypology;
  geometry: GeoJSONPolygon;
  metrics: ParcelMetrics;
  configuration: ParcelConfiguration;
}

export type ParcelTypology = 'I' | 'II' | 'L' | 'U' | 'O' | 'LI';

export interface GeoJSONPolygon {
  type: 'Polygon';
  coordinates: [number, number][][];
}

export interface ParcelMetrics {
  area: number;
  scr: number;
  far: number;
  openSpace: number;
  openSpaceRatio: number;
}

export interface ParcelConfiguration {
  buildingTypology: BuildingTypology;
  variant: string;
  spans: number[];
  depth: number;
  rotation: number;
  score: number;
}

export type BuildingTypology = 'Point' | 'Slab' | 'L' | 'U' | 'O';

export interface BuildingResult {
  id: string;
  typology: BuildingTypology;
  parcelId: string;
  coreIds: string[];
  geometry: BuildingGeometry;
  metrics: BuildingMetrics;
  floors: FloorResult[];
  template?: TemplateInfo;
  parking?: ParkingInfo;
}

export interface TemplateInfo {
  id: string;
  name: string;
  category: string;
}

export interface ParkingInfo {
  strategy: string;
  spaces: number;
  levels: number;
  efficiency: number;
}

export interface BuildingGeometry {
  footprint: GeoJSONPolygon;
  height: number;
  floors: number;
}

export interface BuildingMetrics {
  gfa: number;
  nfa: number;
  efficiency: number;
  totalUnits: number;
}

export interface FloorResult {
  level: number;
  floorType: string;
  units: UnitResult[];
}

export interface UnitResult {
  id: string;
  typeId: string;
  position: Position;
  orientation: number;
}

export interface Position {
  x: number;
  y: number;
  z: number;
}

export interface CoreResult {
  id: string;
  typeId: string;
  buildingId: string;
  position: Position;
  rotation: number;
  floors: {
    start: number;
    end: number;
  };
}

export interface Summary {
  optimization: OptimizationSummary;
  metrics: TotalMetrics;
  unitMix: Record<string, number>;
}

export interface OptimizationSummary {
  inputArea: number;
  configurationsGenerated: number;
  configurationsEvaluated: number;
  optimizationTime: number;
  selectedScore: number;
}

export interface TotalMetrics {
  totalGFA: number;
  totalNFA: number;
  totalUnits: number;
  parkingSpaces: number;
  efficiency: number;
  far: number;
  scr: number;
}

// ============= Library Types =============

export interface CoreTypeDefinition {
  id: string;
  name: string;
  category: string;
  circulationType: string;
  dimensions: CoreDimensions;
  staircases?: StaircaseSpec[];
  elevators?: ElevatorSpec[];
  corridor?: CorridorSpec;
  unitSlots?: UnitSlot[];
  metrics?: CoreMetrics;
  accessible?: boolean;
}

export interface CoreDimensions {
  width: number;
  depth: number;
  area: number;
  spans: number;
  gridModule: number;
}

export interface StaircaseSpec {
  id: string;
  type: string;
  width: number;
  position: { x: number; y: number; z: number };
  fireRating?: string;
  pressurized?: boolean;
}

export interface ElevatorSpec {
  id: string;
  type: string;
  capacity?: number;
  speed?: number;
  shaftSize?: { width: number; depth: number };
  position: { x: number; y: number; z: number };
}

export interface CorridorSpec {
  type: string;
  width: number;
  length?: number;
  naturalLight?: boolean;
}

export interface UnitSlot {
  id: string;
  position: { x: number; y: number; z: number };
  orientation?: number;
  compatibleTypes?: string[];
  width?: number;
  depth?: number;
  corner?: boolean;
  viewDirection?: string;
}

export interface CoreMetrics {
  grossArea: number;
  netArea: number;
  circulationArea: number;
  efficiency: number;
  maxTravelDistance: number;
  unitsPerFloor: number;
}

export interface UnitTypeDefinition {
  id: string;
  name: string;
  category: string;
  bedrooms: number;
  bathrooms: number;
  dimensions: UnitDimensions;
  rooms?: RoomSpec[];
  fixtures?: FixtureSchedule;
  finishes?: FinishSpec;
  accessibility?: AccessibilityFeatures;
  economics?: UnitEconomics;
  targetOccupancy?: number;
  throughUnit?: boolean;
  tier?: string;
}

export interface UnitDimensions {
  nfa: number;
  gfa: number;
  width: number;
  depth: number;
  floorHeight: number;
  ceilingHeight: number;
  balconyArea?: number;
}

export interface RoomSpec {
  id: string;
  name: string;
  type: string;
  area: number;
  width?: number;
  depth?: number;
  naturalLight?: boolean;
}

export interface FixtureSchedule {
  kitchen?: FixtureItem[];
  bathroom?: FixtureItem[];
  mechanical?: FixtureItem[];
}

export interface FixtureItem {
  name: string;
  quantity: number;
  model?: string;
  cost?: number;
}

export interface FinishSpec {
  tier: string;
  floors?: Record<string, string>;
  walls?: Record<string, string>;
  ceilings?: Record<string, string>;
  costPerSqm?: number;
}

export interface AccessibilityFeatures {
  adaCompliant?: boolean;
  wheelchairAccessible?: boolean;
  wideDoorways?: boolean;
  rollInShower?: boolean;
  loweredCounters?: boolean;
  grabBars?: boolean;
}

export interface UnitEconomics {
  constructionCostPerSqm?: number;
  totalConstructionCost?: number;
  rentalRate?: number;
  salePrice?: number;
  pricePerSqm?: number;
  marketTier?: string;
}

// ============= Analysis Types =============

export interface SiteAnalysis {
  area: number;
  perimeter: number;
  typology: ParcelTypology;
  edges: ParcelEdge[];
  buildableZone: [number, number][];
  buildableArea: number;
  compatibleBuildings: BuildingTypology[];
  primaryOrientation: number;
  aspectRatio: number;
  compactness: number;
  boundingBox: BoundingBox;
  metadata: AnalysisMetadata;
}

export interface ParcelEdge {
  index: number;
  start: [number, number];
  end: [number, number];
  length: number;
  angle: number;
  edgeType: 'street' | 'property' | 'alley' | 'easement' | 'water';
  street?: {
    name?: string;
    type: string;
    width: number;
    sidewalkWidth?: number;
  };
}

export interface BoundingBox {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
  width: number;
  height: number;
}

export interface AnalysisMetadata {
  vertexCount: number;
  streetEdgeCount: number;
  totalStreetLength: number;
  isConvex: boolean;
  isRegular: boolean;
}

// ============= API Response Types =============

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: ApiError;
  meta?: ResponseMeta;
}

export interface ApiError {
  code: string;
  message: string;
  details?: unknown;
}

export interface ResponseMeta {
  executionTime: number;
  version: string;
  timestamp: string;
}
