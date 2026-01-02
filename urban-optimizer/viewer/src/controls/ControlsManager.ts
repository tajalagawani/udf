/**
 * Controls Manager
 *
 * Manages TransformControls and interaction modes
 */

import * as THREE from 'three';
import { TransformControls } from 'three/examples/jsm/controls/TransformControls.js';
import { SceneManager } from '../core/SceneManager';
import { stateManager } from '../state/StateManager';
import { InteractionMode, TransformMode } from '../types';

export class ControlsManager {
  private sceneManager: SceneManager;
  private transformControls: TransformControls;
  private selectedObject: THREE.Object3D | null = null;
  private hoveredObject: THREE.Object3D | null = null;

  // Drawing state
  private isDrawing = false;
  private drawingPoints: THREE.Vector3[] = [];
  private drawingLine: THREE.Line | null = null;
  private groundPlane = new THREE.Plane(new THREE.Vector3(0, 1, 0), 0);

  // Interaction
  private isDragging = false;

  // Callbacks
  private onParcelComplete: ((polygon: [number, number][]) => void) | null = null;
  private onObjectTransformed: ((object: THREE.Object3D) => void) | null = null;
  private onParcelEdited: ((parcelId: string, polygon: [number, number][]) => void) | null = null;

  // Parcel editing state
  private editingParcel: THREE.Object3D | null = null;
  private parcelHandles: THREE.Mesh[] = [];
  private draggedHandle: THREE.Mesh | null = null;
  private handleIndex: number = -1;

  constructor(sceneManager: SceneManager) {
    this.sceneManager = sceneManager;

    // Initialize TransformControls
    this.transformControls = new TransformControls(
      sceneManager.camera,
      sceneManager.renderer.domElement
    );
    this.transformControls.setSize(0.8);
    sceneManager.controlGroup.add(this.transformControls);

    // Setup TransformControls events
    this.transformControls.addEventListener('dragging-changed', (event) => {
      // Disable orbit controls while transforming
      const dragging = event.value as boolean;
      sceneManager.controls.enabled = !dragging;
      this.isDragging = dragging;

      if (!dragging && this.selectedObject && this.selectedObject.parent) {
        // Transform ended, trigger callback
        if (this.onObjectTransformed) {
          this.onObjectTransformed(this.selectedObject);
        }
      }
    });

    // Setup mouse events
    this.setupMouseEvents();

    // Setup keyboard shortcuts
    this.setupKeyboardEvents();
  }

  private setupMouseEvents(): void {
    const canvas = this.sceneManager.renderer.domElement;

    canvas.addEventListener('mousemove', this.onMouseMove.bind(this));
    canvas.addEventListener('mousedown', this.onMouseDown.bind(this));
    canvas.addEventListener('mouseup', this.onMouseUp.bind(this));
    canvas.addEventListener('dblclick', this.onDoubleClick.bind(this));
    canvas.addEventListener('contextmenu', this.onContextMenu.bind(this));
  }

  private setupKeyboardEvents(): void {
    window.addEventListener('keydown', this.onKeyDown.bind(this));
  }

  private onMouseMove(event: MouseEvent): void {
    this.sceneManager.updateMousePosition(event);
    const state = stateManager.getState();

    if (state.controls.mode === 'draw' && this.isDrawing) {
      this.updateDrawingPreview(event);
    } else if (this.draggedHandle) {
      // Handle dragging for parcel editing
      this.updateHandleDrag(event);
    } else {
      // Always update hover for selection feedback
      this.updateHover();
      // Check for handle hover in edit mode
      if (state.controls.mode === 'edit' && this.editingParcel) {
        this.updateHandleHover();
      }
    }

    // Update status bar coordinates
    const worldPos = this.sceneManager.getWorldPosition(event.clientX, event.clientY, this.groundPlane);
    if (worldPos) {
      const coordsEl = document.getElementById('status-coords');
      if (coordsEl) {
        coordsEl.textContent = `X: ${worldPos.x.toFixed(1)} Z: ${worldPos.z.toFixed(1)}`;
      }
    }
  }

  private onMouseDown(event: MouseEvent): void {
    if (event.button !== 0) return; // Only left click

    const state = stateManager.getState();

    if (state.controls.mode === 'draw') {
      this.addDrawingPoint(event);
    } else if (state.controls.mode === 'edit' && this.editingParcel) {
      // Check if clicking on a handle
      const handle = this.getHandleUnderMouse();
      if (handle) {
        this.startHandleDrag(handle, event);
        return;
      }
    }

    if (!this.isDragging && !this.draggedHandle) {
      // Allow selection in select and edit modes
      this.selectObject();
    }
  }

  private onMouseUp(): void {
    if (this.draggedHandle) {
      this.endHandleDrag();
    }
  }

  private onDoubleClick(_event: MouseEvent): void {
    const state = stateManager.getState();

    if (state.controls.mode === 'draw' && this.drawingPoints.length >= 3) {
      this.completeDrawing();
    } else if (state.controls.mode === 'select' && this.hoveredObject) {
      // Enter edit mode for building
      if (this.hoveredObject.userData.type === 'building') {
        stateManager.setMode('edit');
        this.selectObject();
      }
    }
  }

  private onContextMenu(event: MouseEvent): void {
    event.preventDefault();
    // TODO: Show context menu
  }

  private onKeyDown(event: KeyboardEvent): void {
    // Mode shortcuts
    switch (event.key.toLowerCase()) {
      case 'v':
        stateManager.setMode('select');
        break;
      case 'p':
        stateManager.setMode('draw');
        break;
      case 'e':
        stateManager.setMode('edit');
        break;
      case 'g':
        this.setTransformMode('translate');
        break;
      case 'r':
        this.setTransformMode('rotate');
        break;
      case 's':
        if (!event.ctrlKey && !event.metaKey) {
          this.setTransformMode('scale');
        }
        break;
      case 'escape':
        this.cancelCurrentAction();
        break;
      case 'delete':
      case 'backspace':
        this.deleteSelected();
        break;
      case 'z':
        if (event.ctrlKey || event.metaKey) {
          if (event.shiftKey) {
            stateManager.redo();
          } else {
            stateManager.undo();
          }
        }
        break;
    }

    // Drawing shortcuts
    if (stateManager.getState().controls.mode === 'draw') {
      if (event.key === 'Enter' && this.drawingPoints.length >= 3) {
        this.completeDrawing();
      }
    }
  }

  private updateHover(): void {
    const parcels = this.sceneManager.parcelGroup.children;
    const buildings = this.sceneManager.buildingGroup.children;
    const selectables = [...parcels, ...buildings];

    // Skip if no selectables
    if (selectables.length === 0) {
      this.sceneManager.renderer.domElement.style.cursor = 'default';
      return;
    }

    const intersects = this.sceneManager.raycast(selectables);

    if (intersects.length > 0) {
      const hitObject = intersects[0].object;
      // Find the parent group (building or parcel)
      let object: THREE.Object3D | null = hitObject;
      while (object && object.parent) {
        if (object.userData.type === 'building' || object.userData.type === 'parcel') {
          break;
        }
        object = object.parent;
      }

      if (object && object.userData.type && object !== this.hoveredObject) {
        // Reset previous hover
        if (this.hoveredObject) {
          this.setObjectHoverState(this.hoveredObject, false);
        }

        this.hoveredObject = object;
        this.setObjectHoverState(object, true);
        stateManager.setHoveredObject(object.name);

        this.sceneManager.renderer.domElement.style.cursor = 'pointer';
      }
    } else {
      if (this.hoveredObject) {
        this.setObjectHoverState(this.hoveredObject, false);
        this.hoveredObject = null;
        stateManager.setHoveredObject(null);
      }
      this.sceneManager.renderer.domElement.style.cursor = 'default';
    }
  }

  private _findSelectableParent(object: THREE.Object3D): THREE.Object3D | null {
    let current: THREE.Object3D | null = object;
    while (current) {
      if (current.userData.type === 'building' || current.userData.type === 'parcel') {
        return current;
      }
      current = current.parent;
    }
    return null;
  }

  private setObjectHoverState(object: THREE.Object3D, hovered: boolean): void {
    if (!object) return;
    if (object === this.selectedObject) return;

    object.traverse((child) => {
      if (child instanceof THREE.Mesh) {
        const material = child.material as THREE.MeshStandardMaterial;
        if (material.emissive) {
          if (hovered) {
            material.emissive.setHex(0x1e3a5f);
            material.emissiveIntensity = 0.3;
          } else {
            material.emissive.setHex(0x000000);
            material.emissiveIntensity = 0;
          }
        }
      }
    });
  }

  private selectObject(): void {
    // Deselect previous
    if (this.selectedObject) {
      this.setObjectSelectedState(this.selectedObject, false);
      this.transformControls.detach();
      this.endParcelEditing();
    }

    // Select hovered object if valid
    if (this.hoveredObject && this.hoveredObject.userData.type) {
      this.selectedObject = this.hoveredObject;
      this.setObjectSelectedState(this.selectedObject, true);
      stateManager.setSelectedObject(this.selectedObject.name);

      const state = stateManager.getState();

      // Start parcel editing if in edit mode and selected a parcel
      if (state.controls.mode === 'edit' && this.selectedObject.userData.type === 'parcel') {
        this.startParcelEditing(this.selectedObject);
      } else {
        // Attach transform controls for buildings
        this.transformControls.attach(this.selectedObject);
      }

      console.log('Selected:', this.selectedObject.name, this.selectedObject.userData.type);
    } else {
      this.selectedObject = null;
      stateManager.setSelectedObject(null);
    }
  }

  private setObjectSelectedState(object: THREE.Object3D, selected: boolean): void {
    if (!object) return;

    object.traverse((child) => {
      if (child instanceof THREE.Mesh) {
        const material = child.material as THREE.MeshStandardMaterial;
        if (material.emissive) {
          if (selected) {
            material.emissive.setHex(0x1e40af);
            material.emissiveIntensity = 0.4;
          } else {
            material.emissive.setHex(0x000000);
            material.emissiveIntensity = 0;
          }
        }
      }
    });
  }

  public setTransformMode(mode: TransformMode): void {
    stateManager.setTransformMode(mode);
    this.transformControls.setMode(mode);
  }

  // ============= Drawing Mode =============

  public startDrawing(): void {
    this.isDrawing = true;
    this.drawingPoints = [];
    stateManager.clearDrawingVertices();
    this.sceneManager.renderer.domElement.style.cursor = 'crosshair';

    // Create drawing line
    const geometry = new THREE.BufferGeometry();
    const material = new THREE.LineBasicMaterial({ color: 0x10b981, linewidth: 2 });
    this.drawingLine = new THREE.Line(geometry, material);
    this.sceneManager.uiGroup.add(this.drawingLine);

    console.log('Drawing mode started - click to add points, double-click or Enter to complete');
  }

  private addDrawingPoint(event: MouseEvent): void {
    const worldPos = this.sceneManager.getWorldPosition(event.clientX, event.clientY, this.groundPlane);
    if (!worldPos) return;

    // Snap to grid if enabled
    const state = stateManager.getState();
    const point = state.controls.snapToGrid
      ? this.sceneManager.snapToGrid(worldPos, state.controls.gridSize)
      : worldPos;

    // Check if closing the polygon
    if (this.drawingPoints.length >= 3) {
      const firstPoint = this.drawingPoints[0];
      const distance = point.distanceTo(firstPoint);
      if (distance < 3) {
        this.completeDrawing();
        return;
      }
    }

    this.drawingPoints.push(point.clone());
    stateManager.addDrawingVertex(point);
    console.log(`Point ${this.drawingPoints.length} added at (${point.x.toFixed(1)}, ${point.z.toFixed(1)}). Need ${Math.max(0, 3 - this.drawingPoints.length)} more points to complete.`);

    // Add point marker
    const markerGeometry = new THREE.SphereGeometry(0.8, 16, 16);
    const markerMaterial = new THREE.MeshBasicMaterial({ color: 0x10b981 });
    const marker = new THREE.Mesh(markerGeometry, markerMaterial);
    marker.position.copy(point);
    marker.position.y = 0.5;
    this.sceneManager.uiGroup.add(marker);

    this.updateDrawingLine();
  }

  private updateDrawingPreview(event: MouseEvent): void {
    if (this.drawingPoints.length === 0) return;

    const worldPos = this.sceneManager.getWorldPosition(event.clientX, event.clientY, this.groundPlane);
    if (!worldPos) return;

    const state = stateManager.getState();
    const point = state.controls.snapToGrid
      ? this.sceneManager.snapToGrid(worldPos, state.controls.gridSize)
      : worldPos;

    this.updateDrawingLine(point);
  }

  private updateDrawingLine(previewPoint?: THREE.Vector3): void {
    if (!this.drawingLine) return;

    const points = [...this.drawingPoints];
    if (previewPoint) {
      points.push(previewPoint);
    }
    if (points.length > 1) {
      points.push(points[0].clone()); // Close preview
    }

    const positions = new Float32Array(points.length * 3);
    points.forEach((p, i) => {
      positions[i * 3] = p.x;
      positions[i * 3 + 1] = 0.2;
      positions[i * 3 + 2] = p.z;
    });

    this.drawingLine.geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3));
    this.drawingLine.geometry.attributes.position.needsUpdate = true;
  }

  private completeDrawing(): void {
    if (this.drawingPoints.length < 3) {
      console.log('Need at least 3 points to complete polygon');
      return;
    }

    // Convert to polygon format
    const polygon: [number, number][] = this.drawingPoints.map((p) => [p.x, p.z]);
    console.log('Parcel completed with', polygon.length, 'vertices. Optimizing...');

    // Clean up drawing UI
    this.cleanupDrawing();

    // Notify callback
    if (this.onParcelComplete) {
      this.onParcelComplete(polygon);
    }

    this.isDrawing = false;
    stateManager.setMode('select');
  }

  private cleanupDrawing(): void {
    // Remove drawing line
    if (this.drawingLine) {
      this.sceneManager.uiGroup.remove(this.drawingLine);
      this.drawingLine.geometry.dispose();
      this.drawingLine = null;
    }

    // Remove point markers
    const markers = this.sceneManager.uiGroup.children.filter(
      (child) => child instanceof THREE.Mesh
    );
    markers.forEach((marker) => {
      this.sceneManager.uiGroup.remove(marker);
      (marker as THREE.Mesh).geometry.dispose();
    });

    this.drawingPoints = [];
    stateManager.clearDrawingVertices();
    this.sceneManager.renderer.domElement.style.cursor = 'default';
  }

  private cancelCurrentAction(): void {
    const state = stateManager.getState();

    if (state.controls.mode === 'draw') {
      this.cleanupDrawing();
      this.isDrawing = false;
    }

    stateManager.setMode('select');
  }

  private deleteSelected(): void {
    if (!this.selectedObject) return;

    // TODO: Implement delete with undo support
    console.log('Delete:', this.selectedObject.name);
  }

  // ============= Parcel Editing =============

  /**
   * Start editing a parcel - creates vertex handles
   */
  public startParcelEditing(parcel: THREE.Object3D): void {
    this.endParcelEditing(); // Clean up any previous editing

    if (parcel.userData.type !== 'parcel') return;

    this.editingParcel = parcel;
    const polygon: [number, number][] = parcel.userData.polygon;

    // Create handles for each vertex
    const handleGeometry = new THREE.SphereGeometry(1.5, 16, 16);
    const handleMaterial = new THREE.MeshBasicMaterial({ color: 0x10b981 });

    polygon.forEach(([x, z], index) => {
      const handle = new THREE.Mesh(handleGeometry.clone(), handleMaterial.clone());
      handle.position.set(x, 0.5, z);
      handle.userData = {
        type: 'parcel-handle',
        parcelId: parcel.name,
        vertexIndex: index,
      };
      handle.name = `handle-${parcel.name}-${index}`;
      this.sceneManager.uiGroup.add(handle);
      this.parcelHandles.push(handle);
    });

    console.log(`Started editing parcel ${parcel.name} with ${polygon.length} vertices`);
  }

  /**
   * End parcel editing - removes handles
   */
  public endParcelEditing(): void {
    this.parcelHandles.forEach((handle) => {
      this.sceneManager.uiGroup.remove(handle);
      handle.geometry.dispose();
      (handle.material as THREE.MeshBasicMaterial).dispose();
    });
    this.parcelHandles = [];
    this.editingParcel = null;
    this.draggedHandle = null;
    this.handleIndex = -1;
  }

  /**
   * Get handle under mouse cursor
   */
  private getHandleUnderMouse(): THREE.Mesh | null {
    if (this.parcelHandles.length === 0) return null;

    const intersects = this.sceneManager.raycast(this.parcelHandles);
    return intersects.length > 0 ? intersects[0].object as THREE.Mesh : null;
  }

  /**
   * Update handle hover state
   */
  private updateHandleHover(): void {
    const handle = this.getHandleUnderMouse();

    this.parcelHandles.forEach((h) => {
      const material = h.material as THREE.MeshBasicMaterial;
      if (h === handle) {
        material.color.setHex(0xfbbf24); // Yellow on hover
        this.sceneManager.renderer.domElement.style.cursor = 'grab';
      } else if (h !== this.draggedHandle) {
        material.color.setHex(0x10b981); // Green default
      }
    });

    if (!handle && !this.draggedHandle) {
      this.sceneManager.renderer.domElement.style.cursor = 'default';
    }
  }

  /**
   * Start dragging a handle
   */
  private startHandleDrag(handle: THREE.Mesh, event: MouseEvent): void {
    this.draggedHandle = handle;
    this.handleIndex = handle.userData.vertexIndex;
    (handle.material as THREE.MeshBasicMaterial).color.setHex(0xef4444); // Red while dragging
    this.sceneManager.renderer.domElement.style.cursor = 'grabbing';
    this.sceneManager.controls.enabled = false; // Disable orbit controls
    event.preventDefault();
    event.stopPropagation();
  }

  /**
   * Update handle position during drag
   */
  private updateHandleDrag(event: MouseEvent): void {
    if (!this.draggedHandle || !this.editingParcel) return;

    const worldPos = this.sceneManager.getWorldPosition(event.clientX, event.clientY, this.groundPlane);
    if (!worldPos) return;

    // Snap to grid if enabled
    const state = stateManager.getState();
    const point = state.controls.snapToGrid
      ? this.sceneManager.snapToGrid(worldPos, state.controls.gridSize)
      : worldPos;

    // Update handle position
    this.draggedHandle.position.set(point.x, 0.5, point.z);

    // Update parcel polygon in userData
    const polygon: [number, number][] = [...this.editingParcel.userData.polygon];
    polygon[this.handleIndex] = [point.x, point.z];
    this.editingParcel.userData.polygon = polygon;

    // Update parcel geometry
    this.updateParcelGeometry(this.editingParcel, polygon);
  }

  /**
   * End handle drag
   */
  private endHandleDrag(): void {
    if (!this.draggedHandle || !this.editingParcel) {
      this.draggedHandle = null;
      return;
    }

    // Reset handle color
    (this.draggedHandle.material as THREE.MeshBasicMaterial).color.setHex(0x10b981);

    // Re-enable orbit controls
    this.sceneManager.controls.enabled = true;
    this.sceneManager.renderer.domElement.style.cursor = 'default';

    // Trigger callback with updated polygon
    const polygon: [number, number][] = this.editingParcel.userData.polygon;
    console.log(`Parcel ${this.editingParcel.name} edited:`, polygon);

    if (this.onParcelEdited) {
      this.onParcelEdited(this.editingParcel.name, polygon);
    }

    this.draggedHandle = null;
  }

  /**
   * Update parcel geometry with new polygon
   */
  private updateParcelGeometry(parcel: THREE.Object3D, polygon: [number, number][]): void {
    // Find and update the fill mesh
    const fillMesh = parcel.getObjectByName('parcel-fill') as THREE.Mesh;
    if (fillMesh) {
      fillMesh.geometry.dispose();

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

      const newGeometry = new THREE.ShapeGeometry(shape);
      newGeometry.rotateX(-Math.PI / 2);
      fillMesh.geometry = newGeometry;
    }

    // Find and update the outline - uses Vector3 directly
    const outlineMesh = parcel.getObjectByName('parcel-outline') as THREE.Line;
    if (outlineMesh) {
      outlineMesh.geometry.dispose();

      const outlinePoints = polygon.map(([x, z]) => new THREE.Vector3(x, 0.1, z));
      outlinePoints.push(outlinePoints[0].clone()); // Close the loop

      const newGeometry = new THREE.BufferGeometry().setFromPoints(outlinePoints);
      outlineMesh.geometry = newGeometry;
    }
  }

  // ============= Public Methods =============

  public setMode(mode: InteractionMode): void {
    stateManager.setMode(mode);

    // Cleanup previous mode
    if (this.isDrawing) {
      this.cleanupDrawing();
      this.isDrawing = false;
    }

    // End parcel editing when leaving edit mode
    if (mode !== 'edit') {
      this.endParcelEditing();
    }

    if (mode !== 'select' && mode !== 'edit') {
      if (this.selectedObject) {
        this.setObjectSelectedState(this.selectedObject, false);
        this.transformControls.detach();
        this.selectedObject = null;
        stateManager.setSelectedObject(null);
      }
    }

    if (mode === 'draw') {
      this.startDrawing();
    }

    // If entering edit mode with a parcel selected, start editing it
    if (mode === 'edit' && this.selectedObject?.userData.type === 'parcel') {
      this.startParcelEditing(this.selectedObject);
    }

    // Update status
    const modeNames: Record<InteractionMode, string> = {
      select: 'Select Mode',
      draw: 'Draw Parcel',
      edit: 'Edit Parcel',
      analysis: 'Analysis View',
    };
    const statusEl = document.getElementById('status-mode');
    if (statusEl) {
      statusEl.textContent = modeNames[mode];
    }
  }

  public onParcelCompleted(callback: (polygon: [number, number][]) => void): void {
    this.onParcelComplete = callback;
  }

  public onTransformEnd(callback: (object: THREE.Object3D) => void): void {
    this.onObjectTransformed = callback;
  }

  public onParcelEdit(callback: (parcelId: string, polygon: [number, number][]) => void): void {
    this.onParcelEdited = callback;
  }

  public focusOnSelected(): void {
    if (this.selectedObject) {
      this.sceneManager.focusOnObject(this.selectedObject);
    }
  }

  public clearSelection(): void {
    if (this.selectedObject) {
      if (this.selectedObject.parent) {
        this.setObjectSelectedState(this.selectedObject, false);
      }
      this.transformControls.detach();
      this.selectedObject = null;
      stateManager.setSelectedObject(null);
    }
    if (this.hoveredObject) {
      this.hoveredObject = null;
      stateManager.setHoveredObject(null);
    }
  }

  public dispose(): void {
    this.transformControls.dispose();
    this.cleanupDrawing();
  }
}
