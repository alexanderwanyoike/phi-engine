import type { Component, ComponentConstructor } from './Component';
import type { Mesh3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { SceneAccessor } from './SceneAccessor';
import type { Sprite2D } from './Sprite2D';
import { Transform2D } from './Transform2D';
import { Transform3D } from './Transform3D';

/**
 * Live scene entity holding spatial transforms, visual/light components,
 * and attached TypeScript `Component` behaviors.
 */
export class Entity {
  public readonly id: number;

  public name: string;

  public tag: string;

  public transform2d: Transform2D;

  public hasTransform2d: boolean;

  public sprite2d: Sprite2D | null;

  public transform3d: Transform3D;

  public hasTransform3d: boolean;

  public mesh3d: Mesh3D | null;

  public pointLight: PointLight | null;

  /** @internal */
  public _alive = true;

  /** @internal */
  public readonly _components: Component[] = [];

  private readonly _scene: SceneAccessor;

  private readonly _logger: (msg: string) => void;

  constructor(
    id: number,
    name: string,
    tag: string,
    scene: SceneAccessor,
    logger: (msg: string) => void,
  ) {
    this.id = id;
    this.name = name;
    this.tag = tag;
    this.transform2d = new Transform2D();
    this.hasTransform2d = false;
    this.sprite2d = null;
    this.transform3d = new Transform3D();
    this.hasTransform3d = false;
    this.mesh3d = null;
    this.pointLight = null;
    this._scene = scene;
    this._logger = logger;
  }

  get isAlive(): boolean {
    return this._alive;
  }

  addComponent<T extends Component>(ctor: ComponentConstructor<T>, props?: Partial<T>): T {
    const instance = new ctor();
    instance.entity = this;
    instance.scene = this._scene;
    if (props) {
      Object.assign(instance, props);
    }
    this._components.push(instance);
    return instance;
  }

  getComponent<T extends Component>(ctor: ComponentConstructor<T>): T | null {
    for (const c of this._components) {
      if (c instanceof ctor) {
        return c;
      }
    }
    return null;
  }

  destroy(): void {
    if (this._alive) {
      this._scene.destroy(this);
    }
  }

  /** @internal */
  _log(message: string): void {
    this._logger(message);
  }
}
