/**
 * Scene Manager
 *
 * Core Three.js scene setup and management
 */

import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { MaterialPalette } from '../types';

export class SceneManager {
  public scene: THREE.Scene;
  public camera: THREE.PerspectiveCamera;
  public renderer: THREE.WebGLRenderer;
  public controls: OrbitControls;
  public materials: MaterialPalette;

  private canvas: HTMLCanvasElement;
  private animationId: number = 0;
  private clock: THREE.Clock;
  private frameCount: number = 0;
  private lastFpsUpdate: number = 0;
  private currentFps: number = 60;

  // Scene layers
  public groundGroup: THREE.Group;
  public parcelGroup: THREE.Group;
  public buildingGroup: THREE.Group;
  public controlGroup: THREE.Group;
  public uiGroup: THREE.Group;

  // Grid
  private gridHelper: THREE.GridHelper;

  // Raycaster for picking
  public raycaster: THREE.Raycaster;
  public mouse: THREE.Vector2;

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.clock = new THREE.Clock();
    this.raycaster = new THREE.Raycaster();
    this.mouse = new THREE.Vector2();

    // Initialize scene
    this.scene = new THREE.Scene();
    this.scene.background = new THREE.Color(0x1a1a2e);

    // Initialize camera
    this.camera = new THREE.PerspectiveCamera(
      50,
      window.innerWidth / window.innerHeight,
      0.1,
      10000
    );
    this.camera.position.set(100, 150, 100);
    this.camera.lookAt(0, 0, 0);

    // Initialize renderer
    this.renderer = new THREE.WebGLRenderer({
      canvas,
      antialias: true,
      alpha: true,
    });
    this.renderer.setSize(window.innerWidth, window.innerHeight);
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    this.renderer.shadowMap.enabled = true;
    this.renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1.2;

    // Initialize controls
    this.controls = new OrbitControls(this.camera, this.renderer.domElement);
    this.controls.enableDamping = true;
    this.controls.dampingFactor = 0.05;
    this.controls.minDistance = 20;
    this.controls.maxDistance = 500;
    this.controls.maxPolarAngle = Math.PI / 2.1;
    this.controls.target.set(0, 0, 0);

    // Initialize materials
    this.materials = this.createMaterials();

    // Create scene groups
    this.groundGroup = new THREE.Group();
    this.groundGroup.name = 'ground';
    this.scene.add(this.groundGroup);

    this.parcelGroup = new THREE.Group();
    this.parcelGroup.name = 'parcels';
    this.scene.add(this.parcelGroup);

    this.buildingGroup = new THREE.Group();
    this.buildingGroup.name = 'buildings';
    this.scene.add(this.buildingGroup);

    this.controlGroup = new THREE.Group();
    this.controlGroup.name = 'controls';
    this.scene.add(this.controlGroup);

    this.uiGroup = new THREE.Group();
    this.uiGroup.name = 'ui';
    this.scene.add(this.uiGroup);

    // Create grid
    this.gridHelper = new THREE.GridHelper(200, 40, 0x444444, 0x333333);
    this.gridHelper.position.y = 0.01;
    this.groundGroup.add(this.gridHelper);

    // Setup lighting
    this.setupLighting();

    // Setup ground plane
    this.setupGround();

    // Handle resize
    window.addEventListener('resize', this.onResize.bind(this));
  }

  private createMaterials(): MaterialPalette {
    return {
      building: new THREE.MeshStandardMaterial({
        color: 0x4a90d9,
        metalness: 0.1,
        roughness: 0.6,
      }),
      buildingSelected: new THREE.MeshStandardMaterial({
        color: 0x3b82f6,
        metalness: 0.2,
        roughness: 0.4,
        emissive: 0x1e40af,
        emissiveIntensity: 0.2,
      }),
      buildingHover: new THREE.MeshStandardMaterial({
        color: 0x60a5fa,
        metalness: 0.15,
        roughness: 0.5,
      }),
      floor: new THREE.MeshStandardMaterial({
        color: 0x374151,
        metalness: 0.1,
        roughness: 0.8,
        side: THREE.DoubleSide,
      }),
      core: new THREE.MeshStandardMaterial({
        color: 0xef4444,
        metalness: 0.1,
        roughness: 0.7,
      }),
      parcel: new THREE.MeshStandardMaterial({
        color: 0x10b981,
        transparent: true,
        opacity: 0.3,
        side: THREE.DoubleSide,
      }),
      parcelOutline: new THREE.LineBasicMaterial({
        color: 0x10b981,
        linewidth: 2,
      }),
      handle: new THREE.MeshStandardMaterial({
        color: 0xf59e0b,
        metalness: 0.3,
        roughness: 0.4,
      }),
      handleHover: new THREE.MeshStandardMaterial({
        color: 0xfbbf24,
        metalness: 0.4,
        roughness: 0.3,
        emissive: 0xf59e0b,
        emissiveIntensity: 0.3,
      }),
      ghost: new THREE.MeshStandardMaterial({
        color: 0x3b82f6,
        transparent: true,
        opacity: 0.4,
        depthWrite: false,
      }),
      constraint: new THREE.MeshBasicMaterial({
        color: 0xef4444,
        transparent: true,
        opacity: 0.2,
        side: THREE.DoubleSide,
      }),
      grid: new THREE.LineBasicMaterial({
        color: 0x333333,
      }),
    };
  }

  private setupLighting(): void {
    // Ambient light
    const ambientLight = new THREE.AmbientLight(0xffffff, 0.4);
    this.scene.add(ambientLight);

    // Main directional light (sun)
    const sunLight = new THREE.DirectionalLight(0xffffff, 1.0);
    sunLight.position.set(100, 150, 50);
    sunLight.castShadow = true;
    sunLight.shadow.mapSize.width = 2048;
    sunLight.shadow.mapSize.height = 2048;
    sunLight.shadow.camera.near = 10;
    sunLight.shadow.camera.far = 400;
    sunLight.shadow.camera.left = -150;
    sunLight.shadow.camera.right = 150;
    sunLight.shadow.camera.top = 150;
    sunLight.shadow.camera.bottom = -150;
    sunLight.shadow.bias = -0.0001;
    this.scene.add(sunLight);

    // Fill light
    const fillLight = new THREE.DirectionalLight(0x87ceeb, 0.3);
    fillLight.position.set(-50, 80, -50);
    this.scene.add(fillLight);

    // Hemisphere light for sky/ground
    const hemisphereLight = new THREE.HemisphereLight(0x87ceeb, 0x444444, 0.3);
    this.scene.add(hemisphereLight);
  }

  private setupGround(): void {
    // Ground plane
    const groundGeometry = new THREE.PlaneGeometry(500, 500);
    const groundMaterial = new THREE.MeshStandardMaterial({
      color: 0x1f2937,
      metalness: 0,
      roughness: 0.9,
    });
    const ground = new THREE.Mesh(groundGeometry, groundMaterial);
    ground.rotation.x = -Math.PI / 2;
    ground.position.y = 0;
    ground.receiveShadow = true;
    ground.name = 'ground';
    this.groundGroup.add(ground);
  }

  public setGridVisible(visible: boolean): void {
    this.gridHelper.visible = visible;
  }

  public onResize(): void {
    const width = window.innerWidth;
    const height = window.innerHeight;

    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();
    this.renderer.setSize(width, height);
  }

  public updateMousePosition(event: MouseEvent): void {
    const rect = this.canvas.getBoundingClientRect();
    this.mouse.x = ((event.clientX - rect.left) / rect.width) * 2 - 1;
    this.mouse.y = -((event.clientY - rect.top) / rect.height) * 2 + 1;
  }

  public raycast(objects: THREE.Object3D[]): THREE.Intersection[] {
    this.raycaster.setFromCamera(this.mouse, this.camera);
    return this.raycaster.intersectObjects(objects, true);
  }

  public getWorldPosition(screenX: number, screenY: number, plane: THREE.Plane): THREE.Vector3 | null {
    const ndcX = (screenX / window.innerWidth) * 2 - 1;
    const ndcY = -(screenY / window.innerHeight) * 2 + 1;

    this.raycaster.setFromCamera(new THREE.Vector2(ndcX, ndcY), this.camera);

    const target = new THREE.Vector3();
    const intersects = this.raycaster.ray.intersectPlane(plane, target);

    return intersects ? target : null;
  }

  public snapToGrid(position: THREE.Vector3, gridSize: number): THREE.Vector3 {
    return new THREE.Vector3(
      Math.round(position.x / gridSize) * gridSize,
      position.y,
      Math.round(position.z / gridSize) * gridSize
    );
  }

  public focusOnObject(object: THREE.Object3D, padding: number = 1.5): void {
    const box = new THREE.Box3().setFromObject(object);
    const center = box.getCenter(new THREE.Vector3());
    const size = box.getSize(new THREE.Vector3());

    const maxDim = Math.max(size.x, size.y, size.z);
    const fov = this.camera.fov * (Math.PI / 180);
    const distance = (maxDim / 2) / Math.tan(fov / 2) * padding;

    const direction = this.camera.position.clone().sub(this.controls.target).normalize();
    const newPosition = center.clone().add(direction.multiplyScalar(distance));

    // Animate camera
    this.animateCamera(newPosition, center);
  }

  private animateCamera(position: THREE.Vector3, target: THREE.Vector3): void {
    const startPosition = this.camera.position.clone();
    const startTarget = this.controls.target.clone();
    const duration = 500;
    const startTime = performance.now();

    const animate = () => {
      const elapsed = performance.now() - startTime;
      const t = Math.min(elapsed / duration, 1);
      const eased = this.easeOutCubic(t);

      this.camera.position.lerpVectors(startPosition, position, eased);
      this.controls.target.lerpVectors(startTarget, target, eased);
      this.controls.update();

      if (t < 1) {
        requestAnimationFrame(animate);
      }
    };

    animate();
  }

  private easeOutCubic(t: number): number {
    return 1 - Math.pow(1 - t, 3);
  }

  public getFps(): number {
    return this.currentFps;
  }

  public start(renderCallback?: () => void): void {
    const animate = () => {
      this.animationId = requestAnimationFrame(animate);

      // Keep clock running for consistent timing
      this.clock.getDelta();

      // Update FPS
      this.frameCount++;
      const now = performance.now();
      if (now - this.lastFpsUpdate >= 1000) {
        this.currentFps = Math.round(this.frameCount * 1000 / (now - this.lastFpsUpdate));
        this.frameCount = 0;
        this.lastFpsUpdate = now;
      }

      // Update controls
      this.controls.update();

      // Custom render callback
      if (renderCallback) {
        renderCallback();
      }

      // Render scene
      this.renderer.render(this.scene, this.camera);
    };

    animate();
  }

  public stop(): void {
    if (this.animationId) {
      cancelAnimationFrame(this.animationId);
    }
  }

  public dispose(): void {
    this.stop();
    this.renderer.dispose();
    this.controls.dispose();

    // Dispose materials
    Object.values(this.materials).forEach((material) => {
      material.dispose();
    });

    window.removeEventListener('resize', this.onResize.bind(this));
  }
}
