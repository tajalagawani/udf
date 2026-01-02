/**
 * LOD (Level of Detail) Manager
 *
 * Manages level of detail for buildings based on camera distance
 */

import * as THREE from 'three';

export interface LODLevel {
  distance: number;
  detail: 'high' | 'medium' | 'low' | 'box';
}

const LOD_LEVELS: LODLevel[] = [
  { distance: 50, detail: 'high' },
  { distance: 150, detail: 'medium' },
  { distance: 300, detail: 'low' },
  { distance: 500, detail: 'box' },
];

export class LODManager {
  private camera: THREE.Camera;
  private buildings: Map<string, THREE.LOD> = new Map();
  private updateInterval: ReturnType<typeof setInterval> | null = null;

  constructor(camera: THREE.Camera) {
    this.camera = camera;
  }

  /**
   * Create LOD object for a building
   */
  public createBuildingLOD(
    buildingId: string,
    footprint: [number, number][],
    height: number,
    materials: {
      high: THREE.Material;
      medium: THREE.Material;
      low: THREE.Material;
      box: THREE.Material;
    }
  ): THREE.LOD {
    const lod = new THREE.LOD();
    lod.name = buildingId;
    lod.userData = { type: 'building-lod' };

    // High detail - full extruded geometry
    const highDetail = this.createHighDetailMesh(footprint, height, materials.high);
    lod.addLevel(highDetail, LOD_LEVELS[0].distance);

    // Medium detail - simplified geometry
    const mediumDetail = this.createMediumDetailMesh(footprint, height, materials.medium);
    lod.addLevel(mediumDetail, LOD_LEVELS[1].distance);

    // Low detail - even simpler
    const lowDetail = this.createLowDetailMesh(footprint, height, materials.low);
    lod.addLevel(lowDetail, LOD_LEVELS[2].distance);

    // Box - just a bounding box
    const boxDetail = this.createBoxMesh(footprint, height, materials.box);
    lod.addLevel(boxDetail, LOD_LEVELS[3].distance);

    this.buildings.set(buildingId, lod);
    return lod;
  }

  /**
   * Create high detail mesh with full geometry
   */
  private createHighDetailMesh(
    footprint: [number, number][],
    height: number,
    material: THREE.Material
  ): THREE.Mesh {
    const shape = new THREE.Shape();
    footprint.forEach(([x, y], i) => {
      if (i === 0) {
        shape.moveTo(x, y);
      } else {
        shape.lineTo(x, y);
      }
    });
    shape.closePath();

    const geometry = new THREE.ExtrudeGeometry(shape, {
      steps: 1,
      depth: height,
      bevelEnabled: false,
    });
    geometry.rotateX(-Math.PI / 2);

    return new THREE.Mesh(geometry, material);
  }

  /**
   * Create medium detail mesh
   */
  private createMediumDetailMesh(
    footprint: [number, number][],
    height: number,
    material: THREE.Material
  ): THREE.Mesh {
    // Simplify footprint to fewer points
    const simplified = this.simplifyPolygon(footprint, 4);
    return this.createHighDetailMesh(simplified, height, material);
  }

  /**
   * Create low detail mesh
   */
  private createLowDetailMesh(
    footprint: [number, number][],
    height: number,
    material: THREE.Material
  ): THREE.Mesh {
    // Use bounding box of footprint
    const bounds = this.getBounds(footprint);
    const boxFootprint: [number, number][] = [
      [bounds.minX, bounds.minY],
      [bounds.maxX, bounds.minY],
      [bounds.maxX, bounds.maxY],
      [bounds.minX, bounds.maxY],
    ];
    return this.createHighDetailMesh(boxFootprint, height, material);
  }

  /**
   * Create simple box mesh
   */
  private createBoxMesh(
    footprint: [number, number][],
    height: number,
    material: THREE.Material
  ): THREE.Mesh {
    const bounds = this.getBounds(footprint);
    const width = bounds.maxX - bounds.minX;
    const depth = bounds.maxY - bounds.minY;

    const geometry = new THREE.BoxGeometry(width, height, depth);
    geometry.translate(
      (bounds.minX + bounds.maxX) / 2,
      height / 2,
      (bounds.minY + bounds.maxY) / 2
    );

    return new THREE.Mesh(geometry, material);
  }

  /**
   * Simplify polygon to target number of points
   */
  private simplifyPolygon(
    polygon: [number, number][],
    targetPoints: number
  ): [number, number][] {
    if (polygon.length <= targetPoints) {
      return polygon;
    }

    // Simple reduction - keep every nth point
    const step = Math.ceil(polygon.length / targetPoints);
    const result: [number, number][] = [];
    for (let i = 0; i < polygon.length; i += step) {
      result.push(polygon[i]);
    }

    return result;
  }

  /**
   * Get bounding box of polygon
   */
  private getBounds(polygon: [number, number][]): {
    minX: number;
    maxX: number;
    minY: number;
    maxY: number;
  } {
    let minX = Infinity;
    let maxX = -Infinity;
    let minY = Infinity;
    let maxY = -Infinity;

    polygon.forEach(([x, y]) => {
      minX = Math.min(minX, x);
      maxX = Math.max(maxX, x);
      minY = Math.min(minY, y);
      maxY = Math.max(maxY, y);
    });

    return { minX, maxX, minY, maxY };
  }

  /**
   * Update LOD levels based on camera position
   */
  public update(): void {
    this.buildings.forEach((lod) => {
      lod.update(this.camera);
    });
  }

  /**
   * Start automatic LOD updates
   */
  public startAutoUpdate(intervalMs: number = 100): void {
    if (this.updateInterval) {
      clearInterval(this.updateInterval);
    }
    this.updateInterval = setInterval(() => this.update(), intervalMs);
  }

  /**
   * Stop automatic LOD updates
   */
  public stopAutoUpdate(): void {
    if (this.updateInterval) {
      clearInterval(this.updateInterval);
      this.updateInterval = null;
    }
  }

  /**
   * Remove a building's LOD
   */
  public removeBuildingLOD(buildingId: string): void {
    const lod = this.buildings.get(buildingId);
    if (lod) {
      lod.traverse((child) => {
        if (child instanceof THREE.Mesh) {
          child.geometry.dispose();
        }
      });
      this.buildings.delete(buildingId);
    }
  }

  /**
   * Clear all LOD objects
   */
  public clear(): void {
    this.buildings.forEach((_lod, id) => {
      this.removeBuildingLOD(id);
    });
  }

  /**
   * Dispose resources
   */
  public dispose(): void {
    this.stopAutoUpdate();
    this.clear();
  }
}
