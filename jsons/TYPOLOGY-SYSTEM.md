# Urban Design Typology System

A comprehensive guide to parcel and building typologies for urban density optimization.

---

## Table of Contents

1. [Interlinked Scales](#interlinked-scales)
2. [Cores](#cores)
3. [Overview](#overview)
4. [Parcel Typologies](#parcel-typologies)
5. [Building Typologies](#building-typologies)
6. [Building Variants](#building-variants)
7. [Span Configurations](#span-configurations)
8. [Configuration Evaluation](#configuration-evaluation)
9. [Optimization Metrics](#optimization-metrics)

---

## Interlinked Scales of Urban Planning

The system operates across five hierarchical scales, each building upon the previous:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                                                                             │
│   ┌─────────┐      ┌─────────┐      ┌─────────┐      ┌─────────┐      ┌─────────┐
│   │         │      │         │      │         │      │         │      │         │
│   │  CORE   │─────▶│BUILDING │─────▶│ PARCEL  │─────▶│ NETWORK │─────▶│  URBAN  │
│   │         │      │         │      │         │      │         │      │         │
│   └─────────┘      └─────────┘      └─────────┘      └─────────┘      └─────────┘
│        │                │                │                │                │
│   Consists of      Arranged in      Result of        Includes         Includes
│        │                │                │                │                │
│        ▼                ▼                ▼                ▼                ▼
│   Living Units      Cores           Buildings         Parcels         Networks
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Scale Definitions

| Scale | Definition | Contains |
|-------|------------|----------|
| **01. Core** | A staircase with all attached living units | Living units, vertical circulation |
| **02. Building** | The building body | Multiple cores |
| **03. Parcel** | A configuration of any number of buildings on a piece of land without any street network | Buildings, open spaces |
| **04. Network** | The street network | Parcels, streets, infrastructure |
| **05. Urban** | Any district features, such as parks | Networks, public spaces, amenities |

### Scale Relationships

**Upward (Composition):**
- Core → Building: Buildings **consist of** cores
- Building → Parcel: Buildings **arranged in** parcels
- Parcel → Network: Parcels are **result of** network
- Network → Urban: Networks **included in** urban

**Downward (Compliance):**
- Urban → Network: Networks **comply to** urban rules
- Network → Parcel: Parcels **defined by** network
- Parcel → Building: Buildings **arranged in** parcel
- Building → Core: Cores **consist of** building

### Objects and Site Tools

| Concept | Description |
|---------|-------------|
| **Objects** | A general term for instances of all scales. All site tools and areas in the map view will get added as Objects. |
| **Site Tools** | Manually specify geometry and guide the algorithm. Available in the map view in Hektar. |

---

## Cores

A **Core** is the smallest buildable unit in the urban planning hierarchy. It consists of one staircase with all attached living units (apartments).

### Core Concept

```text
┌─────────────────────────────────────────────────────────────────┐
│                          CORE LAYOUT                             │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│    ┌──────────┐    ┌──────────┐    ┌──────────┐                 │
│    │          │    │          │    │          │                 │
│    │   UNIT   │    │  STAIR   │    │   UNIT   │                 │
│    │   2BR    │    │  + ELEV  │    │   1BR    │                 │
│    │          │    │          │    │          │                 │
│    └──────────┘    └──────────┘    └──────────┘                 │
│                                                                  │
│    ◄────────────── DEPTH (11-18m) ──────────────►               │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### Core Properties

| Property | Description | Typical Values |
|----------|-------------|----------------|
| **Depth** | Distance from corridor to facade | 11-13m (standard), 16-18m (point house) |
| **Width** | Core width (spans × 6m) | 12-18m (2-3 spans) |
| **Staircase Position** | Location of vertical circulation | center, end, corner |
| **Corridor Type** | Access configuration | single-loaded, double-loaded, point-access |
| **Efficiency** | NFA/GFA ratio | 75-85% |

### Staircase Configurations

#### Double-Loaded (Most Efficient)

```text
┌────────────────────────────────────────────────┐
│  UNIT  │  UNIT  │        │  UNIT  │  UNIT     │
│  2BR   │  1BR   │ STAIR  │  1BR   │  2BR      │
│        │        │  ████  │        │           │
├────────┴────────┤  ████  ├────────┴───────────┤
│    CORRIDOR     │  ████  │     CORRIDOR       │
├────────┬────────┤        ├────────┬───────────┤
│  UNIT  │  UNIT  │        │  UNIT  │  UNIT     │
│  2BR   │  1BR   │        │  1BR   │  2BR      │
└────────────────────────────────────────────────┘
         ↑
    Units on BOTH sides of corridor
    Efficiency: 80-85%
```

#### Single-Loaded (Better Views/Light)

```text
┌────────────────────────────────────────────────┐
│  UNIT  │  UNIT  │  UNIT  │  UNIT  │  UNIT     │
│  2BR   │  1BR   │  1BR   │  2BR   │  STUDIO   │
│        │        │        │        │           │
├────────┴────────┴────────┴────────┴───────────┤
│                  CORRIDOR                      │
├───────────────────────────────────────────────┤
│      STAIR       │         OPEN / BALCONY     │
│       ████       │                            │
└────────────────────────────────────────────────┘
         ↑
    Units on ONE side only
    Efficiency: 70-75%
```

#### Point-Access (Tower Core)

```text
        ┌───────────────────┐
        │       UNIT        │
        │        3BR        │
        │                   │
┌───────┼───────────────────┼───────┐
│ UNIT  │      STAIR        │ UNIT  │
│  2BR  │       ████        │  2BR  │
│       │       ████        │       │
└───────┼───────────────────┼───────┘
        │       UNIT        │
        │        3BR        │
        │                   │
        └───────────────────┘
                ↑
    Units radiate from central core
    Efficiency: 75-80%
```

### Core Naming Convention

Cores follow a structured naming pattern:

```text
[DEPTH]-[CORRIDOR]-[VARIANT]

Examples:
  11-DL-1   → 11m depth, Double-Loaded, variant 1
  13-SL-2   → 13m depth, Single-Loaded, variant 2
  16-PT-1   → 16m depth, Point-access, variant 1
```

| Code | Meaning |
|------|---------|
| 11, 13 | Standard depths (meters) |
| 16, 18 | Point house depths (meters) |
| DL | Double-Loaded corridor |
| SL | Single-Loaded corridor |
| PT | Point-access (tower) |
| GA | Gallery-Access |

### Unit Types Within Cores

| Unit Type | Typical Area | Bedrooms | Aspects |
|-----------|--------------|----------|---------|
| Studio | 25-35 m² | 0 | Single |
| 1BR | 40-55 m² | 1 | Single/Dual |
| 2BR | 60-80 m² | 2 | Dual |
| 3BR | 85-110 m² | 3 | Dual/Corner |
| 4BR | 110-140 m² | 4 | Corner/Through |
| Penthouse | 150+ m² | 3-5 | Multi |

### Core Metrics

```text
┌─────────────────────────────────────────────────────────────────┐
│                      CORE METRICS EXAMPLE                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Core Type: 13-DL-1                                             │
│  ─────────────────                                              │
│  Dimensions:        13m × 18m (3 spans)                         │
│  Gross Floor Area:  234 m² per floor                            │
│  Net Floor Area:    187 m² per floor                            │
│  Efficiency:        80%                                          │
│                                                                  │
│  Units per floor:   4 (2× 2BR + 2× 1BR)                         │
│  Units per core:    4 × floors                                  │
│                                                                  │
│  20-floor building: 80 units from single core                   │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### Core to Building Relationship

Buildings are composed of one or more cores arranged in various configurations:

```text
POINT BUILDING (1 core)
┌─────────┐
│  CORE   │
│    1    │
└─────────┘

SLAB BUILDING (3 cores, linear)
┌─────────┬─────────┬─────────┐
│  CORE   │  CORE   │  CORE   │
│    1    │    2    │    3    │
└─────────┴─────────┴─────────┘

L-BUILDING (4 cores, L-arrangement)
┌─────────┬─────────┐
│  CORE   │  CORE   │
│    1    │    2    │
└─────────┼─────────┘
          │  CORE   │
          │    3    │
          ├─────────┤
          │  CORE   │
          │    4    │
          └─────────┘

U-BUILDING (6 cores)
┌─────────┐         ┌─────────┐
│  CORE   │         │  CORE   │
│    1    │         │    4    │
├─────────┤         ├─────────┤
│  CORE   │         │  CORE   │
│    2    │         │    5    │
├─────────┴─────────┴─────────┤
│  CORE   │         │  CORE   │
│    3    │         │    6    │
└─────────┴─────────┴─────────┘
```

### Core Data Structure (UDF Schema)

```json
{
  "libraries": {
    "coreTypes": {
      "13-DL-1": {
        "id": "13-DL-1",
        "name": "Standard Double-Loaded Core",
        "dimensions": {
          "depth": 13,
          "width": 18,
          "floorHeight": 3.0
        },
        "staircase": {
          "position": "center",
          "type": "double-loaded",
          "hasElevator": true,
          "elevatorCount": 1
        },
        "corridorType": "double-loaded",
        "units": [
          { "position": "north", "unitTypeId": "2BR-A", "count": 1 },
          { "position": "south", "unitTypeId": "2BR-A", "count": 1 },
          { "position": "ne", "unitTypeId": "1BR-A", "count": 1 },
          { "position": "se", "unitTypeId": "1BR-A", "count": 1 }
        ],
        "grossFloorArea": 234,
        "netFloorArea": 187,
        "efficiency": 0.80
      }
    },
    "unitTypes": {
      "2BR-A": {
        "id": "2BR-A",
        "category": "2BR",
        "area": { "gross": 75, "net": 68 },
        "bedrooms": 2,
        "bathrooms": 1,
        "balcony": { "has": true, "area": 6, "type": "projecting" }
      },
      "1BR-A": {
        "id": "1BR-A",
        "category": "1BR",
        "area": { "gross": 50, "net": 45 },
        "bedrooms": 1,
        "bathrooms": 1
      }
    }
  },
  "cores": [
    {
      "id": "core-001",
      "typeId": "13-DL-1",
      "buildingId": "building-001",
      "position": { "x": 0, "y": 0, "z": 0 },
      "rotation": 0,
      "floors": { "start": 1, "end": 20 }
    }
  ]
}
```

---

## Overview

The typology system provides a structured approach to placing buildings on parcels while optimizing for key urban metrics like Floor Area Ratio (FAR) and Site Coverage Ratio (SCR). The system evaluates thousands of configurations per parcel to find optimal solutions.

### Key Concepts

- **Parcel Typology**: Defines which sides of a parcel participate in building placement
- **Building Typology**: Defines the geometric form of the building (Point, Slab, L, U, O)
- **Span Configuration**: Defines the building dimensions (depth, length, number of spans)
- **SCR (Site Coverage Ratio)**: Building footprint area / Total parcel area

---

## Parcel Typologies

The parcel typology determines which sides of a parcel are "built" - meaning buildings will be placed along those edges. This is fundamental to urban design as it affects street presence, courtyard formation, and density distribution.

### Type I (Single Side)

```
┌─────────────┐
│             │
│   PARCEL    │
│             │
├═════════════┤  ← Built side
└─────────────┘
```

| Property | Value |
|----------|-------|
| Built Sides | 1 |
| Description | Single edge development |
| Typical Use | Small lots, edge conditions |
| Building Types | Point, Slab |

### Type II (Parallel Sides)

```
┌═════════════┐  ← Built side
│             │
│   PARCEL    │
│             │
├═════════════┤  ← Built side
└─────────────┘
```

| Property | Value |
|----------|-------|
| Built Sides | 2 (parallel) |
| Description | Opposing edges development |
| Typical Use | Through-block parcels |
| Building Types | Point, Slab (both sides) |

### Type L (Adjacent Sides)

```
┌─────────────┐
│             ║
│   PARCEL    ║  ← Built side
│             ║
├═════════════╝
└─────────────┘
      ↑
   Built side
```

| Property | Value |
|----------|-------|
| Built Sides | 2 (adjacent/corner) |
| Description | Corner development |
| Typical Use | Corner lots |
| Building Types | Point, Slab, L |

### Type U (Three+ Sides)

```
┌═════════════┐  ← Built side
│             ║
│   PARCEL    ║  ← Built side
│             ║
├═════════════╝
└─────────────┘
      ↑
   Built side
```

| Property | Value |
|----------|-------|
| Built Sides | 3+ |
| Description | Multi-edge development with courtyard potential |
| Typical Use | Mid-block parcels |
| Building Types | Point, Slab, L, U |

### Type O (Perimeter)

```
┌═════════════┐
║             ║
║   PARCEL    ║  ← All sides built
║             ║
╠═════════════╣
╚═════════════╝
```

| Property | Value |
|----------|-------|
| Built Sides | 4 (full perimeter) |
| Description | Full perimeter development |
| Typical Use | Block-sized parcels |
| Building Types | Point, Slab, L, U, O |

### Type LI (5+ Sided Parcels)

```
      ╱═══╲
     ╱     ╲
    ║ PARCEL║
    ║       ║
    ╠═══════╣
    ╚═══════╝
```

| Property | Value |
|----------|-------|
| Built Sides | 5+ (irregular) |
| Description | Complex polygon development |
| Typical Use | Irregular lots, triangular parcels |
| Building Types | Adapted forms |

---

## Building Typologies

Building typologies define the geometric form of structures. Each typology has specific properties that determine how it can be configured and placed.

### Typology Properties Matrix

| Typology | Sides | Kinks | Can Bend | Add Sides | Open Sides |
|----------|-------|-------|----------|-----------|------------|
| Point    | 1     | 0     | No       | No        | 0          |
| Slab     | 1     | 0     | No       | No        | 0          |
| L        | 2     | 1     | Yes      | No        | 0          |
| U        | 3     | 2     | Yes      | Yes       | 1          |
| O        | 4     | 4     | Yes      | Yes       | 0          |

### Point (Tower)

```
    ┌───┐
    │   │
    │   │
    │   │
    └───┘
```

**Characteristics:**
- Compact footprint
- Single vertical mass
- No bending capability
- Ideal for high-rise

**Dimensions:**
- Depth: 16-18m (point house depth)
- Spans: 2-3
- Typical floors: 20-50+

### Slab (Bar)

```
┌───────────────────────┐
│                       │
└───────────────────────┘
```

**Characteristics:**
- Linear form
- Extended along one axis
- No bending capability
- Good for mid-rise housing

**Dimensions:**
- Depth: 11-13m (standard depth)
- Length: 12-24m per span
- Spans: 2-8

### L-Shape

```
┌───────────────────────┐
│                       │
│           ┌───────────┘
│           │
│           │
└───────────┘
```

**Characteristics:**
- Two connected wings
- One kink point
- Can bend (L-Bent variant)
- Corner site optimization

**Dimensions:**
- Depth: 11-13m per wing
- Each wing: 2-8 spans
- Total length: Variable

### U-Shape

```
┌───────────┐   ┌───────────┐
│           │   │           │
│           │   │           │
│           │   │           │
│           └───┘           │
│                           │
└───────────────────────────┘
```

**Characteristics:**
- Three connected wings
- Two kink points
- One open side (courtyard)
- Can bend and add sides

**Dimensions:**
- Depth: 11-13m per wing
- Courtyard width: 15-30m minimum
- Spans per wing: 2-6

### O-Shape (Perimeter Block)

```
┌───────────────────────────┐
│   ┌───────────────────┐   │
│   │                   │   │
│   │     COURTYARD     │   │
│   │                   │   │
│   └───────────────────┘   │
│                           │
└───────────────────────────┘
```

**Characteristics:**
- Full perimeter enclosure
- Four kink points
- Central courtyard
- Maximum site coverage

**Dimensions:**
- Depth: 11-13m per wing
- Minimum courtyard: 20x20m
- Spans per side: 2-8

---

## Building Variants

Building typologies can have variants that modify their base geometry.

### Bent Variants

Bent variants introduce angular deflection at kink points instead of 90-degree corners.

#### L-Bent

```
┌─────────────────────┐
│                    ╱
│                  ╱
│                ╱
│              ╱
│            ╱
└──────────╱
```

- Corner angle: Variable (not 90°)
- Adapts to irregular parcels
- Maintains depth consistency

#### U-Bent

```
┌───────────┐       ┌───────────┐
│            ╲     ╱            │
│             ╲   ╱             │
│              ╲ ╱              │
│               ╳               │
│              ╱ ╲              │
└─────────────╱   ╲─────────────┘
```

- Wing angles: Variable
- Creates dynamic courtyard shapes
- Complex geometry handling

#### O-Bent

```
    ╱───────────────────╲
   ╱                     ╲
  │   ┌───────────────┐   │
  │   │               │   │
  │   │   COURTYARD   │   │
  │   │               │   │
  │   └───────────────┘   │
   ╲                     ╱
    ╲───────────────────╱
```

- All corners: Variable angles
- Irregular perimeter block
- Complex urban infill

### Additional Sides Variants

These variants add extra wing segments to base typologies.

#### U-Additional Sides

```
┌───┐   ┌───────────┐   ┌───┐
│   │   │           │   │   │
│   │   │           │   │   │
│   └───┘           └───┘   │
│                           │
│                           │
└───────────────────────────┘
```

- Base U + extra wing segments
- Creates more enclosed courtyards
- Higher SCR potential

#### O-Additional Sides

```
┌───┐───────────────────┌───┐
│   │   ┌───────────┐   │   │
│   │   │           │   │   │
│   │   │ COURTYARD │   │   │
│   │   │           │   │   │
│   │   └───────────┘   │   │
│   └───────────────────┘   │
└───────────────────────────┘
```

- Base O + corner articulation
- Creates multiple courtyards possible
- Maximum density configuration

---

## Span Configurations

Spans define the building's dimensional modules.

### Depth Configurations

| Type | Depth Range | Use Case |
|------|-------------|----------|
| Standard | 11-13m | Residential slabs, offices |
| Point House | 16-18m | Towers, compact layouts |

### Length Per Span

| Spans | Typical Length |
|-------|----------------|
| 2 spans | 12m |
| 3 spans | 18m |
| 4 spans | 24m |
| 5 spans | 30m |
| 6 spans | 36m |
| 7 spans | 42m |
| 8 spans | 48m |

*Each span = approximately 6m (structural module)*

### Span Configuration Examples

```
2 Spans (12m)          4 Spans (24m)              8 Spans (48m)
┌──────────┐           ┌──────────────────────┐   ┌──────────────────────────────────────────────┐
│  │  │    │           │  │  │  │  │  │  │    │   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │    │
│  │  │    │           │  │  │  │  │  │  │    │   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │    │
└──────────┘           └──────────────────────┘   └──────────────────────────────────────────────┘
     ↑                           ↑                                        ↑
  11-13m depth              11-13m depth                             11-13m depth
```

---

## Configuration Evaluation

The system evaluates thousands of configurations per parcel to find optimal solutions.

### Evaluation Process

```
┌─────────────────────────────────────────────────────────────────┐
│                    CONFIGURATION PIPELINE                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Base Configurations     Mirrors        Rotations                │
│         500+         ×      2       ×      4+                    │
│           │                 │              │                     │
│           └────────────────┼──────────────┘                     │
│                            │                                     │
│                            ▼                                     │
│                    4,000+ Evaluations                           │
│                      per parcel                                  │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### Base Configuration Count

| Typology | Span Variants | Depth Variants | Subtotal |
|----------|---------------|----------------|----------|
| Point    | 2-3           | 2              | ~6       |
| Slab     | 7 (2-8)       | 2              | ~14      |
| L        | 7×7           | 2              | ~98      |
| U        | 7×7×7         | 2              | ~686     |
| O        | 7×7×7×7       | 2              | ~4802    |

*Simplified for common configurations: ~500+ base*

### Mirror Operations

Each configuration is mirrored to test both orientations:
- Original
- X-axis mirror
- (Y-axis mirror for some types)

### Rotation Operations

Configurations are rotated to align with parcel edges:
- 0° (original)
- 90° rotation
- 180° rotation
- 270° rotation
- Additional rotations for irregular parcels

### Total Evaluations

```
500+ base × 2 mirrors × 4 rotations = 4,000+ evaluations per parcel
```

For complex parcels with more rotation options:
```
500+ base × 2 mirrors × 8 rotations = 8,000+ evaluations
```

---

## Optimization Metrics

### Site Coverage Ratio (SCR)

```
SCR = Building Footprint Area / Total Parcel Area
```

**Target Ranges:**
| Zone Type | SCR Target |
|-----------|------------|
| Low Density | 20-35% |
| Medium Density | 35-50% |
| High Density | 50-70% |
| Urban Core | 70-85% |

### SCR Optimization Example

```
Parcel: 50m × 80m = 4,000 m²

Configuration A (Slab):
┌────────────────────────────────────────────────┐
│    ┌─────────────────────────────────────┐     │
│    │          SLAB BUILDING              │     │
│    │          13m × 48m = 624m²          │     │
│    └─────────────────────────────────────┘     │
│                                                │
│                                                │
└────────────────────────────────────────────────┘
SCR = 624 / 4000 = 15.6% ❌ Low

Configuration B (U-Shape):
┌────────────────────────────────────────────────┐
│  ┌────────┐                       ┌────────┐   │
│  │        │                       │        │   │
│  │        │                       │        │   │
│  │        └───────────────────────┘        │   │
│  │                                         │   │
│  └─────────────────────────────────────────┘   │
└────────────────────────────────────────────────┘
Footprint = (13×36) + (13×24) + (13×36) = 1,248m²
SCR = 1248 / 4000 = 31.2% ✓ Better

Configuration C (O-Shape):
┌────────────────────────────────────────────────┐
│  ┌─────────────────────────────────────────┐   │
│  │  ┌───────────────────────────────────┐  │   │
│  │  │                                   │  │   │
│  │  │          COURTYARD               │  │   │
│  │  │                                   │  │   │
│  │  └───────────────────────────────────┘  │   │
│  └─────────────────────────────────────────┘   │
└────────────────────────────────────────────────┘
Footprint = Perimeter ring = 2,080m²
SCR = 2080 / 4000 = 52% ✓✓ Optimal
```

### Floor Area Ratio (FAR)

```
FAR = Total Floor Area / Total Parcel Area
```

**Relationship to SCR:**
```
FAR = SCR × Number of Floors
```

**Example:**
- SCR = 50%
- Floors = 8
- FAR = 0.50 × 8 = 4.0

---

## Implementation Notes

### Parcel Analysis Workflow

1. **Input**: Parcel geometry (polygon)
2. **Classify**: Determine parcel typology (I, II, L, U, O, LI)
3. **Generate**: Create all valid building configurations
4. **Evaluate**: Calculate SCR, FAR for each configuration
5. **Rank**: Sort by optimization criteria
6. **Select**: Choose optimal configuration

### Building Placement Rules

1. **Setbacks**: Maintain required distances from parcel edges
2. **Courtyard Minimum**: Ensure minimum courtyard dimensions for light/air
3. **Fire Access**: Maintain emergency vehicle access
4. **Solar Access**: Consider shadow impact on adjacent parcels

### Data Structure Example

```json
{
  "parcel": {
    "id": "P001",
    "typology": "U",
    "builtSides": [0, 1, 2],
    "geometry": { "coordinates": [...] }
  },
  "configuration": {
    "buildingTypology": "U",
    "variant": "bent",
    "spans": [4, 3, 4],
    "depth": 13,
    "rotation": 90,
    "mirrored": false
  },
  "metrics": {
    "scr": 0.48,
    "far": 3.84,
    "footprintArea": 1920,
    "totalFloorArea": 15360
  }
}
```

---

## Appendix: Quick Reference

### Parcel Type Selection

| Parcel Condition | Recommended Type |
|------------------|------------------|
| Single street frontage | I |
| Through-block | II |
| Corner lot | L |
| 3-sided exposure | U |
| Full block | O |
| Irregular polygon | LI |

### Building Type Selection

| Density Goal | Site Size | Recommended Building |
|--------------|-----------|---------------------|
| Low | Any | Point, Slab |
| Medium | Small | L |
| Medium | Large | U |
| High | Large | O |
| Maximum | Any | O + Additional Sides |

### Standard Dimensions

| Element | Dimension |
|---------|-----------|
| Standard depth | 11-13m |
| Point house depth | 16-18m |
| Span length | 6m module |
| Min courtyard | 15m width |
| Floor height | 3.0-3.5m |

---

*Document Version: 1.0*
*Generated for UDF Viewer System*
