# Complete Real-Time 3D Urban Optimizer Viewer Implementation Plan

## Project Overview
Build a real-time 3D urban planning tool where users directly manipulate buildings using Three.js TransformControls, with instant optimization feedback.

## Core Concept
Users interact with **3D objects directly** (not sliders) - grabbing building corners, edges, heights, courtyards - and see optimization results instantly.

## Architecture Components

### 1. Scene Management System

**Scene Structure**
```
Main Scene
├── Ground Plane (with grid)
├── Parcel Layer
│   ├── Parcel Mesh
│   ├── Parcel Outline
│   └── Parcel Handles
├── Building Layer
│   ├── Building Mesh
│   ├── Floor Plates
│   ├── Core Meshes
│   └── Unit Meshes
├── Control Layer
│   ├── TransformControls
│   ├── Custom Gizmos
│   └── Measurement Guides
└── UI Layer (3D)
    ├── Floating Labels
    ├── Dimension Lines
    └── Metric Displays
```

### 2. Direct Manipulation System

**Interactive Elements Using TransformControls**

**Parcel Manipulation**
- Vertex handles for polygon reshaping
- Edge handles for pushing/pulling sides
- Face handle for moving entire parcel
- Corner handles for rotation

**Building Manipulation**
- Height handle (top center) - drag up/down for floors
- Footprint handles (corners) - resize building
- Wing handles (for L/U shapes) - adjust wing lengths
- Courtyard handle (center) - resize internal space
- Rotation handle (arc above building)

**Core Manipulation**
- Individual core position handles
- Core spacing handles (between cores)
- Core type selector (click to cycle types)

**Unit Mix Manipulation**
- Floor-by-floor unit type painting
- Drag-and-drop unit placement
- Visual unit type swapping

### 3. Transform Control Implementation

**Control Types Required**
```
1. TranslateControl - Move objects in X/Z plane
2. ScaleControl - Resize buildings/courtyards  
3. RotateControl - Rotate buildings
4. Custom Height Control - Vertical scaling for floors
5. Custom Vertex Control - Polygon editing
6. Custom Edge Control - Push/pull building faces
7. Custom Spacing Control - Adjust core distribution
```

**Control Manager**
- Detects what user is hovering over
- Switches control type contextually
- Shows appropriate gizmo
- Manages control constraints

### 4. Real-Time Optimization Pipeline

**Optimization Flow**
```
User Interaction
    ↓ (immediate)
Transform Detection
    ↓ (0ms)
Constraint Validation
    ↓ (1ms)
API Call (debounced)
    ↓ (1.7ms)
Geometry Update
    ↓ (5ms)
Visual Feedback
    ↓
Total: <10ms (100+ FPS)
```

**Optimization Triggers**
- Parcel vertex moved
- Building corner dragged
- Height handle adjusted
- Courtyard resized
- Wing length changed
- Building rotated
- Core repositioned

### 5. Visual Feedback Systems

**During Manipulation**
- Ghost preview of new configuration
- Live metrics floating near cursor
- Constraint violation warnings (red highlights)
- Dimension lines showing measurements
- Grid snapping indicators

**After Optimization**
- Smooth morphing to optimized shape
- Unit distribution animation
- Metric counters animating
- Color transitions for density changes
- Success/warning indicators

### 6. 3D UI Elements

**Floating Information Panels**
- Hover over building: Show FAR, units, efficiency
- Hover over floor: Show unit mix for that floor
- Hover over core: Show core type and units served

**3D Measurement Tools**
- Auto-dimension lines for distances
- Area overlay for parcels
- Height indicators for buildings
- Setback visualization lines

**Contextual Menus**
- Right-click on building: Change typology
- Right-click on core: Change core type
- Right-click on floor: Adjust unit mix

### 7. Interaction Modes

**Mode 1: Parcel Drawing**
- Click to place vertices
- See area in real-time
- Auto-close polygon option
- Immediate optimization on completion

**Mode 2: Building Manipulation**
- Select building to show TransformControls
- Drag handles to modify
- Constraints shown as visual limits
- Real-time optimization during drag

**Mode 3: Detailed Editing**
- Double-click to enter building
- Edit individual floors
- Adjust core positions
- Modify unit layouts

**Mode 4: Analysis View**
- Sunlight simulation
- View corridors
- Density heat map
- Parking visualization

### 8. Performance Optimization Strategy

**Level of Detail (LOD) System**
- Far view: Simple boxes
- Medium view: Floor plates visible
- Close view: Units and cores visible
- Detail view: Interior walls and fixtures

**Instancing Strategy**
- Instance all similar units
- Instance repeating floor plates
- Instance standard cores
- Batch material updates

**Update Optimization**
- Dirty flag system for updates
- Partial scene updates only
- Frustum culling aggressive
- Shadow LOD system

### 9. State Management

**Application State**
```
{
  scene: {
    parcels: [],
    buildings: [],
    selectedObject: null,
    activeControl: null,
    hoveredObject: null
  },
  optimization: {
    isOptimizing: false,
    lastResult: {},
    pendingRequest: null,
    cache: Map()
  },
  controls: {
    mode: 'select',
    activeTransform: null,
    snapToGrid: true,
    constraints: {}
  },
  ui: {
    showMetrics: true,
    showDimensions: true,
    showOptimizing: false
  }
}
```

**State Updates**
- Immediate local updates (optimistic)
- Async optimization updates
- Conflict resolution
- Undo/redo stack

### 10. Advanced Interactions

**Multi-Select Operations**
- Box select multiple buildings
- Transform multiple objects together
- Batch optimization

**Snap Systems**
- Grid snapping (1m, 5m, 10m)
- Angular snapping (15°, 45°, 90°)
- Building-to-building snapping
- Setback line snapping

**Gesture Support**
- Pinch to zoom
- Two-finger rotate
- Three-finger pan
- Touch-hold for context menu

### 11. Geometry Generation Pipeline

**Building Generation Steps**
1. Parse optimizer output
2. Generate floor plate geometry
3. Instance floor plates per level
4. Generate core geometry
5. Place cores at positions
6. Generate unit blocks
7. Apply materials by type
8. Add details (balconies, etc.)
9. Merge geometries for performance
10. Add to scene with animations

**Material System**
- PBR materials for realism
- Color coding by unit type
- Transparency for ghost previews
- Emissive for selections
- Custom shaders for effects

### 12. Error Handling & Validation

**Constraint Validation**
- Visual feedback for violations
- Prevent invalid operations
- Show limits as user drags
- Suggest valid alternatives

**Network Handling**
- Queue operations during offline
- Retry failed optimizations
- Show connection status
- Fallback to cached results

### 13. Export & Integration

**Export Formats**
- GLTF/GLB for 3D models
- Screenshots with metrics
- PDF reports
- DXF floor plans
- JSON for data

**Integration Points**
- Import from CAD
- Export to BIM
- Share via URL
- Embed in iframe

## Implementation Guide for Claude Agent

### Setup Requirements
- Three.js with all extensions (TransformControls, OrbitControls, etc.)
- WebSocket or REST client for optimizer API
- State management solution
- Build system (Vite recommended)

### Critical Implementation Details

**TransformControls Setup**
- Create separate control for each manipulation type
- Attach/detach based on selection
- Customize gizmo appearance
- Add constraint system to limit movement

**Real-Time Updates**
- Debounce at 16ms for smooth 60fps
- Use requestAnimationFrame for updates
- Implement predictive updates
- Cache optimization results

**Performance Requirements**
- Maintain 60fps during interaction
- Sub-20ms response to input
- Smooth transitions between states
- Progressive loading for large scenes

### Testing Scenarios
1. Draw complex polygon - should optimize instantly
2. Drag building height - smooth animation
3. Resize courtyard - units redistribute
4. Rotate building - cores reposition
5. Multi-select transform - batch optimize
6. Rapid interactions - no lag or queue buildup
 