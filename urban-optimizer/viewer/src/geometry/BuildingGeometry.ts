/**
 * Building Geometry Generator
 *
 * Creates 3D geometry from optimization results with realistic details
 */

import * as THREE from 'three';
import { BuildingResult, CoreResult } from '../types';

const FLOOR_HEIGHT = 3.1;
const FLOOR_SLAB_THICKNESS = 0.3;
const CORE_SIZE = 6;

export class BuildingGeometry {
  /**
   * Create a building mesh from optimization result
   */
  static createBuilding(
    buildingResult: BuildingResult,
    _materials: {
      building: THREE.Material;
      floor: THREE.Material;
    }
  ): THREE.Group {
    const group = new THREE.Group();
    group.name = buildingResult.id;
    group.userData = {
      type: 'building',
      data: buildingResult,
    };

    // Parse footprint coordinates
    const footprint = buildingResult.geometry.footprint.coordinates[0];
    const floors = buildingResult.geometry.floors;
    const height = buildingResult.geometry.height;

    // Create detailed building with windows
    const buildingMesh = this.createDetailedBuilding(footprint, height, floors);
    buildingMesh.name = 'envelope';
    buildingMesh.castShadow = true;
    buildingMesh.receiveShadow = true;
    group.add(buildingMesh);

    // Create floor slab edges (visible horizontal lines)
    for (let i = 0; i <= floors; i++) {
      const slabEdge = this.createFloorSlabEdge(footprint, i);
      slabEdge.name = `slab-edge-${i}`;
      group.add(slabEdge);
    }

    // Create roof
    const roof = this.createRoof(footprint, height);
    roof.name = 'roof';
    group.add(roof);

    return group;
  }

  /**
   * Create detailed building with window texture
   */
  static createDetailedBuilding(
    footprint: [number, number][],
    height: number,
    floors: number
  ): THREE.Mesh {
    console.log('Creating building with footprint:', footprint, 'height:', height);

    // Create shape from footprint
    // Note: Shape is in XY plane, we need to negate Z because rotateX(-PI/2) flips it
    const shape = new THREE.Shape();
    footprint.forEach(([x, z], i) => {
      if (i === 0) {
        shape.moveTo(x, -z);  // Negate Z to compensate for rotation flip
      } else {
        shape.lineTo(x, -z);
      }
    });
    shape.closePath();

    // Extrude with more steps for better lighting
    const extrudeSettings = {
      steps: Math.max(1, Math.floor(height / 10)),
      depth: height,
      bevelEnabled: false,
    };

    const geometry = new THREE.ExtrudeGeometry(shape, extrudeSettings);
    geometry.rotateX(-Math.PI / 2);

    // Create facade material with window pattern
    const material = this.createFacadeMaterial(floors);
    const mesh = new THREE.Mesh(geometry, material);

    return mesh;
  }

  /**
   * Create facade material with procedural windows
   */
  static createFacadeMaterial(floors: number): THREE.Material {
    // Create a canvas texture for windows
    const canvas = document.createElement('canvas');
    const size = 256;
    canvas.width = size;
    canvas.height = size * 2;
    const ctx = canvas.getContext('2d')!;

    // Background (facade)
    ctx.fillStyle = '#4a6fa5';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // Floor lines
    const floorHeight = canvas.height / Math.max(floors, 10);
    ctx.strokeStyle = '#3d5a80';
    ctx.lineWidth = 2;

    for (let i = 0; i <= floors; i++) {
      const y = i * floorHeight;
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(canvas.width, y);
      ctx.stroke();
    }

    // Windows
    const windowsPerFloor = 4;
    const windowWidth = (canvas.width - 40) / windowsPerFloor;
    const windowHeight = floorHeight * 0.6;

    for (let floor = 0; floor < Math.min(floors, 20); floor++) {
      for (let w = 0; w < windowsPerFloor; w++) {
        const x = 20 + w * windowWidth;
        const y = floor * floorHeight + floorHeight * 0.2;

        // Window frame
        ctx.fillStyle = '#1a1a2e';
        ctx.fillRect(x + 5, y, windowWidth - 10, windowHeight);

        // Glass reflection
        ctx.fillStyle = '#87ceeb';
        ctx.globalAlpha = 0.3;
        ctx.fillRect(x + 8, y + 3, windowWidth - 16, windowHeight - 6);
        ctx.globalAlpha = 1;

        // Glass highlight
        ctx.fillStyle = '#ffffff';
        ctx.globalAlpha = 0.1;
        ctx.fillRect(x + 8, y + 3, (windowWidth - 16) / 3, windowHeight - 6);
        ctx.globalAlpha = 1;
      }
    }

    const texture = new THREE.CanvasTexture(canvas);
    texture.wrapS = THREE.RepeatWrapping;
    texture.wrapT = THREE.RepeatWrapping;
    texture.repeat.set(2, 1);

    return new THREE.MeshStandardMaterial({
      map: texture,
      metalness: 0.2,
      roughness: 0.6,
      side: THREE.DoubleSide,
    });
  }

  /**
   * Create floor slab edge line
   */
  static createFloorSlabEdge(footprint: [number, number][], level: number): THREE.Line {
    const y = level * FLOOR_HEIGHT;
    const points = footprint.map(([x, z]) => new THREE.Vector3(x, y, z));
    points.push(points[0].clone()); // Close loop

    const geometry = new THREE.BufferGeometry().setFromPoints(points);
    const material = new THREE.LineBasicMaterial({
      color: 0x2d3748,
      opacity: 0.5,
      transparent: true,
    });

    return new THREE.Line(geometry, material);
  }

  /**
   * Create roof surface
   */
  static createRoof(footprint: [number, number][], height: number): THREE.Mesh {
    const shape = new THREE.Shape();
    footprint.forEach(([x, z], i) => {
      if (i === 0) {
        shape.moveTo(x, -z);  // Negate Z for rotation
      } else {
        shape.lineTo(x, -z);
      }
    });
    shape.closePath();

    const geometry = new THREE.ShapeGeometry(shape);
    geometry.rotateX(-Math.PI / 2);

    const material = new THREE.MeshStandardMaterial({
      color: 0x374151,
      metalness: 0.3,
      roughness: 0.8,
    });

    const mesh = new THREE.Mesh(geometry, material);
    mesh.position.y = height;

    return mesh;
  }

  /**
   * Create extruded building geometry (simple version)
   */
  static createExtrudedBuilding(
    footprint: [number, number][],
    height: number,
    material: THREE.Material
  ): THREE.Mesh {
    // Create shape from footprint
    // Note: Negate Z to compensate for rotateX(-PI/2) flip
    const shape = new THREE.Shape();
    footprint.forEach(([x, z], i) => {
      if (i === 0) {
        shape.moveTo(x, -z);
      } else {
        shape.lineTo(x, -z);
      }
    });
    shape.closePath();

    // Extrude settings
    const extrudeSettings = {
      steps: 1,
      depth: height,
      bevelEnabled: false,
    };

    const geometry = new THREE.ExtrudeGeometry(shape, extrudeSettings);

    // Rotate to stand up (extrusion is along Z, we want Y up)
    geometry.rotateX(-Math.PI / 2);

    const mesh = new THREE.Mesh(geometry, material);

    return mesh;
  }

  /**
   * Create floor plate at given level
   */
  static createFloorPlate(
    footprint: [number, number][],
    level: number,
    material: THREE.Material
  ): THREE.Mesh {
    const shape = new THREE.Shape();
    footprint.forEach(([x, z], i) => {
      if (i === 0) {
        shape.moveTo(x, -z);  // Negate Z for rotation
      } else {
        shape.lineTo(x, -z);
      }
    });
    shape.closePath();

    const geometry = new THREE.ExtrudeGeometry(shape, {
      steps: 1,
      depth: FLOOR_SLAB_THICKNESS,
      bevelEnabled: false,
    });

    geometry.rotateX(-Math.PI / 2);

    const mesh = new THREE.Mesh(geometry, material);
    mesh.position.y = level * FLOOR_HEIGHT;

    return mesh;
  }

  /**
   * Create core geometry (elevator/stair shaft)
   */
  static createCore(
    coreResult: CoreResult,
    _material: THREE.Material
  ): THREE.Group {
    const group = new THREE.Group();
    const height = (coreResult.floors.end - coreResult.floors.start + 1) * FLOOR_HEIGHT;

    // Core shaft
    const shaftGeometry = new THREE.BoxGeometry(CORE_SIZE, height, CORE_SIZE);
    shaftGeometry.translate(0, height / 2, 0);

    const shaftMaterial = new THREE.MeshStandardMaterial({
      color: 0x6b7280,
      metalness: 0.4,
      roughness: 0.6,
      transparent: true,
      opacity: 0.9,
    });

    const shaft = new THREE.Mesh(shaftGeometry, shaftMaterial);
    shaft.castShadow = true;
    group.add(shaft);

    // Elevator door indicators (on each floor)
    const doorMaterial = new THREE.MeshStandardMaterial({
      color: 0x1f2937,
      metalness: 0.6,
      roughness: 0.4,
    });

    for (let floor = coreResult.floors.start; floor <= coreResult.floors.end; floor++) {
      const doorGeometry = new THREE.BoxGeometry(2, 2.4, 0.1);
      const door = new THREE.Mesh(doorGeometry, doorMaterial);
      door.position.set(0, floor * FLOOR_HEIGHT + 1.2, CORE_SIZE / 2 + 0.05);
      group.add(door);
    }

    // Position the group
    group.position.set(
      coreResult.position.x,
      coreResult.floors.start * FLOOR_HEIGHT,
      coreResult.position.z
    );
    group.rotation.y = (coreResult.rotation * Math.PI) / 180;

    group.name = coreResult.id;
    group.userData = {
      type: 'core',
      data: coreResult,
    };

    return group;
  }

  /**
   * Create height handle for building manipulation
   */
  static createHeightHandle(building: THREE.Group): THREE.Mesh {
    const box = new THREE.Box3().setFromObject(building);
    const height = box.max.y;
    const center = new THREE.Vector3();
    box.getCenter(center);

    const handleGeometry = new THREE.ConeGeometry(2, 4, 8);
    handleGeometry.rotateX(Math.PI);

    const handleMaterial = new THREE.MeshStandardMaterial({
      color: 0xf59e0b,
      metalness: 0.3,
      roughness: 0.4,
    });

    const handle = new THREE.Mesh(handleGeometry, handleMaterial);
    handle.position.set(center.x, height + 3, center.z);
    handle.name = 'height-handle';
    handle.userData = {
      type: 'handle',
      handleType: 'height',
      parentId: building.name,
    };

    return handle;
  }

  /**
   * Create corner handles for building resizing
   */
  static createCornerHandles(footprint: [number, number][]): THREE.Mesh[] {
    const handles: THREE.Mesh[] = [];

    const handleGeometry = new THREE.SphereGeometry(1.5, 16, 16);
    const handleMaterial = new THREE.MeshStandardMaterial({
      color: 0xf59e0b,
      metalness: 0.3,
      roughness: 0.4,
    });

    footprint.forEach(([x, y], index) => {
      const handle = new THREE.Mesh(handleGeometry, handleMaterial.clone());
      handle.position.set(x, 0.5, y);
      handle.name = `corner-handle-${index}`;
      handle.userData = {
        type: 'handle',
        handleType: 'corner',
        index,
      };
      handles.push(handle);
    });

    return handles;
  }

  /**
   * Create parcel mesh from polygon
   */
  static createParcel(
    polygon: [number, number][],
    materials: {
      fill: THREE.Material;
      outline: THREE.Material;
    }
  ): THREE.Group {
    const group = new THREE.Group();

    // Create fill
    // Note: Negate Z for rotateX(-PI/2) compensation
    const shape = new THREE.Shape();
    polygon.forEach(([x, z], i) => {
      if (i === 0) {
        shape.moveTo(x, -z);
      } else {
        shape.lineTo(x, -z);
      }
    });
    shape.closePath();

    const fillGeometry = new THREE.ShapeGeometry(shape);
    fillGeometry.rotateX(-Math.PI / 2);

    const fillMesh = new THREE.Mesh(fillGeometry, materials.fill);
    fillMesh.position.y = 0.02;
    fillMesh.name = 'parcel-fill';
    group.add(fillMesh);

    // Create outline - uses Vector3 directly, so use z as-is
    const outlinePoints = polygon.map(([x, z]) => new THREE.Vector3(x, 0.1, z));
    outlinePoints.push(outlinePoints[0].clone()); // Close the loop

    const outlineGeometry = new THREE.BufferGeometry().setFromPoints(outlinePoints);
    const outlineMesh = new THREE.Line(outlineGeometry, materials.outline);
    outlineMesh.name = 'parcel-outline';
    group.add(outlineMesh);

    return group;
  }

  /**
   * Create vertex handles for parcel editing
   */
  static createParcelHandles(polygon: [number, number][]): THREE.Mesh[] {
    const handles: THREE.Mesh[] = [];

    const handleGeometry = new THREE.SphereGeometry(1, 16, 16);
    const handleMaterial = new THREE.MeshStandardMaterial({
      color: 0x10b981,
      metalness: 0.3,
      roughness: 0.4,
    });

    polygon.forEach(([x, y], index) => {
      const handle = new THREE.Mesh(handleGeometry, handleMaterial.clone());
      handle.position.set(x, 0.5, y);
      handle.name = `vertex-handle-${index}`;
      handle.userData = {
        type: 'handle',
        handleType: 'vertex',
        index,
      };
      handles.push(handle);
    });

    return handles;
  }

  /**
   * Create ghost preview mesh
   */
  static createGhostBuilding(
    footprint: [number, number][],
    height: number,
    material: THREE.Material
  ): THREE.Mesh {
    return this.createExtrudedBuilding(footprint, height, material);
  }

  /**
   * Create dimension lines
   */
  static createDimensionLine(
    start: THREE.Vector3,
    end: THREE.Vector3,
    label: string
  ): THREE.Group {
    const group = new THREE.Group();

    // Line
    const points = [start, end];
    const lineGeometry = new THREE.BufferGeometry().setFromPoints(points);
    const lineMaterial = new THREE.LineBasicMaterial({ color: 0xffffff, opacity: 0.7, transparent: true });
    const line = new THREE.Line(lineGeometry, lineMaterial);
    group.add(line);

    // End caps
    const capGeometry = new THREE.SphereGeometry(0.3, 8, 8);
    const capMaterial = new THREE.MeshBasicMaterial({ color: 0xffffff });

    const startCap = new THREE.Mesh(capGeometry, capMaterial);
    startCap.position.copy(start);
    group.add(startCap);

    const endCap = new THREE.Mesh(capGeometry, capMaterial);
    endCap.position.copy(end);
    group.add(endCap);

    // Label would be added via CSS3DRenderer or sprite
    group.userData.label = label;

    return group;
  }

  /**
   * Update building geometry with new parameters
   */
  static updateBuildingGeometry(
    group: THREE.Group,
    newFootprint: [number, number][],
    newHeight: number,
    material: THREE.Material
  ): void {
    // Remove old envelope
    const oldEnvelope = group.getObjectByName('envelope');
    if (oldEnvelope) {
      group.remove(oldEnvelope);
      (oldEnvelope as THREE.Mesh).geometry.dispose();
    }

    // Create new envelope
    const newEnvelope = this.createExtrudedBuilding(newFootprint, newHeight, material);
    newEnvelope.name = 'envelope';
    newEnvelope.castShadow = true;
    newEnvelope.receiveShadow = true;
    group.add(newEnvelope);
  }
}
