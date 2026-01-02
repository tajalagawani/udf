/**
 * Visual Feedback System
 *
 * Provides ghost previews, dimension lines, and constraint warnings
 */

import * as THREE from 'three';

export class VisualFeedback {
  private scene: THREE.Scene;
  private feedbackGroup: THREE.Group;

  // Ghost preview
  private ghostMesh: THREE.Mesh | null = null;
  private ghostMaterial: THREE.MeshStandardMaterial;

  // Dimension lines
  private dimensionLines: THREE.Group[] = [];

  // Constraint warnings
  private constraintMeshes: THREE.Mesh[] = [];

  constructor(scene: THREE.Scene) {
    this.scene = scene;

    this.feedbackGroup = new THREE.Group();
    this.feedbackGroup.name = 'visual-feedback';
    this.scene.add(this.feedbackGroup);

    // Create ghost material
    this.ghostMaterial = new THREE.MeshStandardMaterial({
      color: 0x3b82f6,
      transparent: true,
      opacity: 0.4,
      depthWrite: false,
      side: THREE.DoubleSide,
    });
  }

  /**
   * Show ghost preview for building transformation
   */
  public showGhostPreview(
    footprint: [number, number][],
    height: number,
    position?: THREE.Vector3
  ): void {
    this.hideGhostPreview();

    // Create shape from footprint
    const shape = new THREE.Shape();
    footprint.forEach(([x, y], i) => {
      if (i === 0) {
        shape.moveTo(x, y);
      } else {
        shape.lineTo(x, y);
      }
    });
    shape.closePath();

    // Create extruded geometry
    const geometry = new THREE.ExtrudeGeometry(shape, {
      steps: 1,
      depth: height,
      bevelEnabled: false,
    });
    geometry.rotateX(-Math.PI / 2);

    this.ghostMesh = new THREE.Mesh(geometry, this.ghostMaterial);
    if (position) {
      this.ghostMesh.position.copy(position);
    }

    this.feedbackGroup.add(this.ghostMesh);
  }

  /**
   * Update ghost preview position/rotation
   */
  public updateGhostPreview(transform: {
    position?: THREE.Vector3;
    rotation?: THREE.Euler;
    scale?: THREE.Vector3;
  }): void {
    if (!this.ghostMesh) return;

    if (transform.position) {
      this.ghostMesh.position.copy(transform.position);
    }
    if (transform.rotation) {
      this.ghostMesh.rotation.copy(transform.rotation);
    }
    if (transform.scale) {
      this.ghostMesh.scale.copy(transform.scale);
    }
  }

  /**
   * Hide ghost preview
   */
  public hideGhostPreview(): void {
    if (this.ghostMesh) {
      this.feedbackGroup.remove(this.ghostMesh);
      this.ghostMesh.geometry.dispose();
      this.ghostMesh = null;
    }
  }

  /**
   * Show dimension line between two points
   */
  public showDimensionLine(
    start: THREE.Vector3,
    end: THREE.Vector3,
    label: string,
    color: number = 0xffffff
  ): THREE.Group {
    const group = new THREE.Group();
    group.name = 'dimension-line';

    // Main line
    const lineMaterial = new THREE.LineBasicMaterial({
      color,
      opacity: 0.8,
      transparent: true,
    });

    const lineGeometry = new THREE.BufferGeometry().setFromPoints([start, end]);
    const line = new THREE.Line(lineGeometry, lineMaterial);
    group.add(line);

    // End caps (small spheres)
    const capGeometry = new THREE.SphereGeometry(0.3, 8, 8);
    const capMaterial = new THREE.MeshBasicMaterial({ color });

    const startCap = new THREE.Mesh(capGeometry, capMaterial);
    startCap.position.copy(start);
    group.add(startCap);

    const endCap = new THREE.Mesh(capGeometry, capMaterial);
    endCap.position.copy(end);
    group.add(endCap);

    // Store label in userData for CSS rendering
    group.userData.label = label;
    group.userData.labelPosition = new THREE.Vector3()
      .addVectors(start, end)
      .multiplyScalar(0.5);

    this.dimensionLines.push(group);
    this.feedbackGroup.add(group);

    return group;
  }

  /**
   * Show building dimensions
   */
  public showBuildingDimensions(building: THREE.Object3D): void {
    this.clearDimensionLines();

    const box = new THREE.Box3().setFromObject(building);
    const size = box.getSize(new THREE.Vector3());
    const min = box.min;
    const max = box.max;

    // Width dimension (X axis)
    this.showDimensionLine(
      new THREE.Vector3(min.x, 0.5, max.z + 2),
      new THREE.Vector3(max.x, 0.5, max.z + 2),
      `${size.x.toFixed(1)}m`,
      0x10b981
    );

    // Depth dimension (Z axis)
    this.showDimensionLine(
      new THREE.Vector3(max.x + 2, 0.5, min.z),
      new THREE.Vector3(max.x + 2, 0.5, max.z),
      `${size.z.toFixed(1)}m`,
      0x3b82f6
    );

    // Height dimension (Y axis)
    this.showDimensionLine(
      new THREE.Vector3(max.x + 2, 0, max.z + 2),
      new THREE.Vector3(max.x + 2, max.y, max.z + 2),
      `${size.y.toFixed(1)}m`,
      0xf59e0b
    );
  }

  /**
   * Clear all dimension lines
   */
  public clearDimensionLines(): void {
    this.dimensionLines.forEach((group) => {
      this.feedbackGroup.remove(group);
      group.traverse((child) => {
        if (child instanceof THREE.Mesh) {
          child.geometry.dispose();
        } else if (child instanceof THREE.Line) {
          child.geometry.dispose();
        }
      });
    });
    this.dimensionLines = [];
  }

  /**
   * Show constraint warning (e.g., setback violation)
   */
  public showConstraintWarning(
    polygon: [number, number][],
    type: 'setback' | 'height' | 'overlap'
  ): void {
    const shape = new THREE.Shape();
    polygon.forEach(([x, y], i) => {
      if (i === 0) {
        shape.moveTo(x, y);
      } else {
        shape.lineTo(x, y);
      }
    });
    shape.closePath();

    const geometry = new THREE.ShapeGeometry(shape);
    geometry.rotateX(-Math.PI / 2);

    const color = type === 'setback' ? 0xef4444 : type === 'height' ? 0xf59e0b : 0x8b5cf6;
    const material = new THREE.MeshBasicMaterial({
      color,
      transparent: true,
      opacity: 0.3,
      side: THREE.DoubleSide,
    });

    const mesh = new THREE.Mesh(geometry, material);
    mesh.position.y = 0.1;
    mesh.name = `constraint-${type}`;

    this.constraintMeshes.push(mesh);
    this.feedbackGroup.add(mesh);
  }

  /**
   * Show setback lines
   */
  public showSetbackLines(
    parcelPolygon: [number, number][],
    setback: { front: number; rear: number; side: number }
  ): void {
    // Offset polygon inward by setback amount
    const offsetPolygon = this.offsetPolygon(parcelPolygon, -setback.side);

    const points = offsetPolygon.map(([x, z]) => new THREE.Vector3(x, 0.15, z));
    points.push(points[0].clone()); // Close loop

    const geometry = new THREE.BufferGeometry().setFromPoints(points);
    const material = new THREE.LineDashedMaterial({
      color: 0xef4444,
      dashSize: 2,
      gapSize: 1,
      opacity: 0.6,
      transparent: true,
    });

    const line = new THREE.Line(geometry, material);
    line.computeLineDistances();
    line.name = 'setback-line';

    this.feedbackGroup.add(line);
  }

  /**
   * Simple polygon offset (shrink/expand)
   */
  private offsetPolygon(
    polygon: [number, number][],
    distance: number
  ): [number, number][] {
    if (polygon.length < 3) return polygon;

    const result: [number, number][] = [];
    const n = polygon.length;

    for (let i = 0; i < n; i++) {
      const p1 = polygon[(i - 1 + n) % n];
      const p2 = polygon[i];
      const p3 = polygon[(i + 1) % n];

      // Calculate edge directions
      const e1 = [p2[0] - p1[0], p2[1] - p1[1]];
      const e2 = [p3[0] - p2[0], p3[1] - p2[1]];

      // Normalize
      const l1 = Math.sqrt(e1[0] * e1[0] + e1[1] * e1[1]);
      const l2 = Math.sqrt(e2[0] * e2[0] + e2[1] * e2[1]);

      if (l1 === 0 || l2 === 0) {
        result.push(p2);
        continue;
      }

      e1[0] /= l1;
      e1[1] /= l1;
      e2[0] /= l2;
      e2[1] /= l2;

      // Calculate normals (perpendicular, pointing inward)
      const n1 = [-e1[1], e1[0]];
      const n2 = [-e2[1], e2[0]];

      // Average normal at vertex
      const avgN = [(n1[0] + n2[0]) / 2, (n1[1] + n2[1]) / 2];
      const avgL = Math.sqrt(avgN[0] * avgN[0] + avgN[1] * avgN[1]);

      if (avgL > 0) {
        avgN[0] /= avgL;
        avgN[1] /= avgL;

        // Calculate miter length
        const dot = n1[0] * n2[0] + n1[1] * n2[1];
        const miterScale = 1 / Math.max(0.5, (1 + dot) / 2);

        result.push([
          p2[0] + avgN[0] * distance * miterScale,
          p2[1] + avgN[1] * distance * miterScale,
        ]);
      } else {
        result.push(p2);
      }
    }

    return result;
  }

  /**
   * Clear constraint warnings
   */
  public clearConstraintWarnings(): void {
    this.constraintMeshes.forEach((mesh) => {
      this.feedbackGroup.remove(mesh);
      mesh.geometry.dispose();
    });
    this.constraintMeshes = [];
  }

  /**
   * Clear all visual feedback
   */
  public clearAll(): void {
    this.hideGhostPreview();
    this.clearDimensionLines();
    this.clearConstraintWarnings();
  }

  /**
   * Dispose resources
   */
  public dispose(): void {
    this.clearAll();
    this.ghostMaterial.dispose();
    this.scene.remove(this.feedbackGroup);
  }
}
