import { Component, registerComponents, Scene } from 'phi-engine/scene';

class TargetSettings extends Component {
  public speed = 0;

  public sprite2d = 0;
  public mesh3d = 0;
  public pointLight = 0;
  public spotLight = 0;
  public removeUi = 0;
  public destroySelf = 0;
}

class BaseSettings extends Component {
  #setting = 0;

  get setting(): number { return this.#setting; }

  set setting(value: number) { this.#setting = value; }
}

class ShadowedSettings extends BaseSettings {
  override get setting(): number { return super.setting; }
}

class CleanupProps extends Component {
  public operation = '';

  override onStart(): void {
    if (this.operation === 'destroy') this.entity.destroy();
    else Scene.change('scenes/after.scn');
  }

  override onDestroy(): void {
    const props = { speeed: 7 };
    this.entity.addComponent(TargetSettings, props);
  }
}

class AttachReserved extends Component {
  public operation = '';
  public key = '';

  override onStart(): void {
    switch (this.operation) {
      case 'addEntity': {
        const props = { speed: 7, entity: this.entity };
        this.entity.addComponent(TargetSettings, props);
        break;
      }
      case 'addScene': {
        const props = { speed: 7, scene: this.scene };
        this.entity.addComponent(TargetSettings, props);
        break;
      }
      case 'addHook': {
        const props = { speed: 7, onStart: () => {} };
        this.entity.addComponent(TargetSettings, props);
        break;
      }
      case 'spawnEntity': {
        const props = { speed: 7, entity: this.entity };
        this.scene.spawn({ components: [{ type: TargetSettings, props }] });
        break;
      }
      case 'spawnHook': {
        const props = { speed: 7, onDestroy: () => {} };
        this.scene.spawn({ components: [{ type: TargetSettings, props }] });
        break;
      }
      case 'dynamic': {
        const props = { speed: 7, [this.key]: 1 };
        this.entity.addComponent(TargetSettings, props);
        break;
      }
      case 'shadowed': {
        this.entity.addComponent(ShadowedSettings, { setting: 7 });
        break;
      }
      case 'spawnUnknown': {
        const props = { speed: 7, [this.key]: 1 };
        this.scene.spawn({ name: 'child', components: [{ type: TargetSettings, props }] });
        break;
      }
      case 'nextScene': {
        Scene.change('scenes/after.scn');
        break;
      }
      case 'prefabUnknown': {
        this.scene.spawnPrefab('prefabs/typo.pfb');
        break;
      }
      case 'valid': {
        const props = { speed: 7 };
        const target = this.entity.addComponent(TargetSettings, props);
        this.transform2d.x = target.speed;
        break;
      }
      default:
        throw new Error('Unknown fixture operation.');
    }
  }
}

registerComponents({ AttachReserved, Target: TargetSettings, ShadowedSettings, CleanupProps });
