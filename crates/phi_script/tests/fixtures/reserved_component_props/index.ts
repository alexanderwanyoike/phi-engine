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

registerComponents({ AttachReserved, Target: TargetSettings });
