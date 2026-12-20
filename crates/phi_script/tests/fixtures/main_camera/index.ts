import { Vector3 } from 'phi-engine/math';
import { Camera, type Camera2DOptions, type Camera3DOptions, type CameraClear, type ViewLayerName } from 'phi-engine/render';

const colour = (clear: CameraClear) => (clear === 'sky' ? null : clear);
import { Component, registerComponents } from 'phi-engine/scene';

class MainCameraProbe extends Component {
  private updates = 0;

  override onStart(): void {
    const old2d = Camera.main2D;
    const old3d = Camera.main3D;
    if (!old2d || !old3d || old2d.position.x !== 2 || old2d.position.y !== 3 ||
        old2d.halfHeight !== 12 || colour(old2d.clear)?.r !== 0.5 ||
        old2d.layers === 'all' || old2d.layers.join(',') !== 'portal' ||
        old3d.position.x !== 1 || old3d.target.z !== -2 || old3d.up.y !== 1 ||
        old3d.fovDegrees !== 50 || old3d.far !== 200 || old3d.near < 0.09 ||
        old3d.layers !== 'all') {
      throw new Error('The main camera fields did not reach the script.');
    }

    const refuses = (call: () => void, property: string) => {
      try {
        call();
      } catch (error) {
        if (error instanceof Error && error.message.includes(property) && error.message.includes('such as')) return;
        throw error;
      }
      throw new Error(`${property} accepted invalid options.`);
    };
    for (const options of [12, 'bad', true, [], null, new Date(), { wrong: 50 }]) {
      refuses(() => Camera.set2D(99, 99, options as unknown as Camera2DOptions), 'Camera.set2D');
      refuses(() => Camera.set3D(Vector3.Zero, Vector3.Up, options as unknown as Camera3DOptions), 'Camera.set3D');
    }
    refuses(() => Camera.set2D(0, 0, { halfHeight: 0.1 }), '0.5');
    for (const fovDegrees of [14, 111, 170]) {
      refuses(() => Camera.set3D(Vector3.Zero, Vector3.Up, { fovDegrees }), '15');
      refuses(() => Camera.set3D(Vector3.Zero, Vector3.Up, { fovDegrees }), '110');
    }
    Camera.set2D(0, 0, { halfHeight: 0.5 });
    for (const fovDegrees of [15, 110]) Camera.set3D(Vector3.Zero, Vector3.Up, { fovDegrees });
    Camera.set2D(4, 5, { halfHeight: 8, layers: ['minimap'] });
    Camera.set3D(new Vector3(10, 20, 30), new Vector3(0, 0, -4), {
      fovDegrees: 80, layers: ['portal'],
    });
    if (Camera.main2D.position.x !== 4 || Camera.main2D.halfHeight !== 8 ||
        Camera.main2D.layers === 'all' || Camera.main2D.layers.join(',') !== 'minimap' ||
        Camera.main3D.position.z !== 30 || Camera.main3D.target.z !== -4 ||
        Camera.main3D.fovDegrees !== 80 || Camera.main3D.layers === 'all' ||
        Camera.main3D.layers.join(',') !== 'portal' || old2d.position.x !== 2 || old3d.position.x !== 1) {
      throw new Error('The camera getters must show the changes in this phase.');
    }
    try {
      Camera.set2D(99, 99, { layers: ['unknown' as ViewLayerName] });
      throw new Error('The camera accepted an unknown view layer.');
    } catch (error) {
      if (!(error instanceof Error) || !error.message.includes('Camera.set2D') ||
          !error.message.includes('unknown') || !error.message.includes('such as')) throw error;
    }
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates === 2) {
      if (Camera.main3D.up.z !== 1 || colour(Camera.main2D.clear)?.g !== 0.5) {
        throw new Error('The camera getters must read the current world state.');
      }
      Camera.set2D(6, 7, { halfHeight: 9 });
      Camera.set3D(new Vector3(5, 6, 7), new Vector3(0, 0, -1), { fovDegrees: 55 });
    }
    if (this.updates === 3) Camera.set2D(6, 7, { layers: 'all' });
  }
}

registerComponents({ MainCameraProbe });
