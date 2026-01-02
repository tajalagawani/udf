# Urban Development Optimization Engine

High-performance urban development optimization engine with Rust WASM core and TypeScript API.

## Features

- **Extensible Type System**: Runtime-loadable type schemas for cores, units, materials, and assemblies
- **4000+ Configuration Generation**: Comprehensive exploration of building configurations per parcel
- **Multi-Parcel Optimization**: Support for I, II, L, U, O parcel typologies
- **Sub-2s Performance**: Optimized algorithms for real-time results
- **UDF v2.0.0 Output**: Standards-compliant output format

## Architecture

```
urban-optimizer/
├── rust-core/           # Rust WASM optimization engine
│   └── src/
│       ├── types/       # Extensible type registry
│       ├── geometry/    # Computational geometry
│       ├── analysis/    # Site analysis
│       ├── generation/  # Configuration generation
│       ├── evaluation/  # Scoring & constraints
│       ├── optimization/# Main pipeline
│       └── wasm/        # JavaScript bindings
├── api/                 # TypeScript Express API
│   └── src/
│       ├── routes/      # REST endpoints
│       ├── services/    # Business logic
│       └── types/       # TypeScript definitions
└── scripts/             # Build & dev scripts
```

## Quick Start

### Prerequisites

- Rust 1.70+ with wasm-pack
- Node.js 18+

### Build

```bash
# Build everything
./scripts/build.sh

# Build WASM only
./scripts/build.sh wasm

# Build API only
./scripts/build.sh api
```

### Development

```bash
# Start API in dev mode
./scripts/dev.sh

# Run tests
./scripts/build.sh test
```

## API Endpoints

### Optimization

```
POST /api/v1/optimize
POST /api/v1/optimize/batch
GET  /api/v1/optimize/status
```

### Analysis

```
POST /api/v1/analyze
POST /api/v1/analyze/batch
POST /api/v1/analyze/compatibility
```

### Libraries

```
GET  /api/v1/libraries
GET  /api/v1/libraries/core-types
GET  /api/v1/libraries/core-types/:id
GET  /api/v1/libraries/unit-types
GET  /api/v1/libraries/unit-types/:id
POST /api/v1/libraries/extensions
GET  /api/v1/libraries/search
```

## Example Request

```bash
curl -X POST http://localhost:3000/api/v1/optimize \
  -H "Content-Type: application/json" \
  -d '{
    "polygon": [[0,0], [60,0], [60,45], [0,45]],
    "constraints": {
      "zoning": {
        "code": "R-5",
        "maxHeight": 30,
        "maxFloors": 10,
        "maxFAR": 4.5,
        "maxSCR": 0.65
      }
    }
  }'
```

## Extending the Type System

Load custom type schemas at runtime:

```typescript
// Load Japanese core types
await fetch('/api/v1/libraries/extensions', {
  method: 'POST',
  body: JSON.stringify({
    name: 'japan-cores',
    extension: {
      version: '1.0.0',
      coreTypes: [
        {
          id: 'JP-DL-8',
          name: 'Japanese 8-Unit Core',
          category: 'DL',
          dimensions: { width: 24, depth: 5.5, spans: 4 }
        }
      ]
    }
  })
});
```

## Configuration Generation

The engine generates 4000+ configurations through combinations:

| Parameter | Values | Count |
|-----------|--------|-------|
| Building Type | Point, Slab, L, U, O | 5 |
| Spans | 2, 3, 4, 5, 6, 7, 8 | 7 |
| Depth | 11, 13, 16, 18 | 4 |
| Rotation | 0°, 90°, 180°, 270° | 4 |
| Mirror | true, false | 2 |

5 × 7 × 4 × 4 × 2 = **1,120 per typology**

## Scoring Formula

Configurations are scored using weighted metrics:

```
score = 0.30 × FAR_normalized +
        0.25 × efficiency +
        0.15 × daylight_factor +
        0.15 × view_quality +
        0.10 × circulation_score +
        0.05 × cost_efficiency
```

## License

MIT
