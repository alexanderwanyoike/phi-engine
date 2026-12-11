import { Quaternion, Vector2, Vector3 } from 'phi-engine/math';
import { Component, registerComponents, Transform2D, Transform3D, type EntityBlueprint, type Transform2DOptions } from 'phi-engine/scene';

class CheckOptions extends Component {
  public operation = '';

  override onStart(): void {
    switch (this.operation) {
      case 'tree': {
        const blueprint = {
          name: 'rejected-parent',
          children: [{ name: 'rejected-child', transform3d: { position: new Vector3(1, 2, 3), x: 4 } }],
        };
        this.expectRangeError(() => this.scene.spawn(blueprint as unknown as EntityBlueprint));
        if (this.scene.findByName('rejected-parent') || this.scene.findByName('rejected-child')) {
          throw new Error('An invalid child transform left part of the tree in the scene.');
        }
        break;
      }
      case 'snapshot': {
        let rotationReads = 0;
        let zReads = 0;
        const two = new Transform2D({
          get rotation() { return ++rotationReads === 1 ? 0.5 : NaN; },
          get z() { return ++zReads === 1 ? 2 : NaN; },
        });
        if (two.rotation !== 0.5 || two.z !== 2 || rotationReads !== 1 || zReads !== 1) {
          throw new Error('The 2D constructor read options again after validation.');
        }
        let quaternionReads = 0;
        const three = new Transform3D({
          get rotation() { return ++quaternionReads === 1 ? Quaternion.Identity : new Quaternion(0, 0, 0, 0); },
        });
        if (quaternionReads !== 1 || three.rotation.w !== 1) {
          throw new Error('The 3D constructor read options again after validation.');
        }
        break;
      }
      case 'scale': {
        const two = new Transform2D({ scale: new Vector2(2, 3) });
        this.expectRangeError(() => { two.scale = new Vector2(7, NaN); });
        if (two.scaleX !== 2 || two.scaleY !== 3) throw new Error('A wrong 2D scale changed the transform.');
        const three = new Transform3D({ scale: new Vector3(2, 3, 4) });
        this.expectRangeError(() => { three.scale = new Vector3(7, 8, Infinity); });
        if (three.scaleX !== 2 || three.scaleY !== 3 || three.scaleZ !== 4) {
          throw new Error('A wrong 3D scale changed the transform.');
        }
        break;
      }
      case 'quaternion': {
        let reads = 0;
        const rotation = Object.create(Quaternion.Identity, {
          w: { get() { return ++reads === 1 ? 1 : 0; } },
        }) as Quaternion;
        const parent = this.scene.spawn({
          name: 'parent',
          children: [{ name: 'child', transform3d: { rotation } }],
        });
        if (reads !== 1 || parent.findChild('child')?.transform3d.rotation.w !== 1) {
          throw new Error('A prepared child did not use the captured quaternion.');
        }
        break;
      }
      case 'diagnostics': {
        const checks: [() => void, string[]][] = [
          [() => new Transform2D(null as unknown as Transform2DOptions), ['new Transform2D', 'null', '{ x: 1 }']],
          [() => new Transform3D({ position: 'bad' as unknown as Vector3 }), ['transform3d.position', 'bad', 'new Vector3']],
          [() => new Transform3D({ rotation: null as unknown as Quaternion }), ['transform3d.rotation', 'null', 'Quaternion.Identity']],
        ];
        for (const [call, terms] of checks) {
          let message = '';
          try { call(); } catch (error) {
            if (error instanceof Error) message = error.message;
          }
          if (!terms.every(term => message.includes(term))) {
            throw new Error(`Wrong diagnostic: ${message}`);
          }
        }
        break;
      }
      case 'prefab': {
        let reads = 0;
        const entity = this.scene.spawnPrefab('prefabs/room.pfb', {
          get transform3d() {
            if (++reads !== 1) throw new Error('The prefab read options again after validation.');
            return { position: new Vector3(3, 4, 5) };
          },
        });
        if (entity.transform3d.x !== 3 || reads !== 1) throw new Error('The prefab getter was not applied.');
        break;
      }
      default:
        throw new Error('Unknown fixture operation.');
    }
  }

  private expectRangeError(call: () => void): void {
    try {
      call();
    } catch (error) {
      if (error instanceof RangeError) return;
      throw error;
    }
    throw new Error('Accepted invalid transform options.');
  }
}

registerComponents({ CheckOptions });
