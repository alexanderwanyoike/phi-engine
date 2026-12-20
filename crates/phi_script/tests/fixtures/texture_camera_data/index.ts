import { Color, Vector3 } from 'phi-engine/math';
import { TextureCamera2D, TextureCamera3D, ViewLayer, type RenderTextureName, type ViewLayerName, type TextureCamera2DOptions, type TextureCamera3DOptions, type ClipPlane } from 'phi-engine/render';
import { Component, registerComponents, type EntityBlueprint } from 'phi-engine/scene';

function refuses(call: () => void, property: string): void {
  try {
    call();
  } catch (error) {
    if (error instanceof Error && error.message.includes(property) && error.message.includes('such as')) {
      return;
    }
    throw error;
  }
  throw new Error(`${property} accepted a wrong value.`);
}

class Lens3D extends Component {
  override onStart(): void {
    const lens = this.get(TextureCamera3D);
    const layer = this.get(ViewLayer);
    if (!lens || !layer || lens.target !== 'portal-view' || layer.name !== 'portal' ||
      lens.fovDegrees !== 50 || lens.order !== 3 || lens.layers === 'all' ||
      lens.layers.join(',') !== 'default,portal' || lens.clear !== 'sky' || lens.clipPlane !== null) {
      throw new Error('The 3D texture camera fields did not reach the script.');
    }
    refuses(() => { lens.target = 'missing' as RenderTextureName; }, 'TextureCamera3D.target');
    refuses(() => { layer.name = 'missing' as ViewLayerName; }, 'ViewLayer.name');
    refuses(() => { lens.layers = ['missing' as ViewLayerName]; }, 'TextureCamera3D.layers');
    refuses(() => { lens.layers = new Array<ViewLayerName>(1); lens.layers = ['default', 'portal']; }, 'TextureCamera3D.layers');
    for (const field of ['near', 'far', 'fovDegrees', 'clear', 'order', 'active', 'layers']) {
      refuses(() => new TextureCamera3D({ target: 'map', [field]: null } as unknown as TextureCamera3DOptions), `TextureCamera3D.${field}`);
    }
    refuses(() => new TextureCamera3D({ target: 'map', near: 300 }), 'TextureCamera3D.near');
    refuses(() => new TextureCamera3D({ target: 'map', far: 0.02 }), 'TextureCamera3D.far');
    refuses(() => { lens.near = 0; }, 'TextureCamera3D.near');
    refuses(() => { lens.far = 0.01; }, 'TextureCamera3D.far');
    refuses(() => { lens.fovDegrees = 180; }, 'TextureCamera3D.fovDegrees');
    refuses(() => { lens.order = 2 ** 31; }, 'TextureCamera3D.order');
    refuses(() => { lens.clipPlane = { point: new Vector3(0, 0, 1), normal: Vector3.Zero }; }, 'TextureCamera3D.clipPlane');
    for (const value of [null, false, 0, []]) {
      for (const [field, kind] of [['textureCamera2d', 'TextureCamera2D'], ['textureCamera3d', 'TextureCamera3D'], ['viewLayer', 'ViewLayer']]) {
        refuses(() => this.scene.spawn({ name: 'WrongView', [field]: value } as unknown as EntityBlueprint), kind);
      }
    }
    refuses(() => { lens.clipPlane = undefined as unknown as ClipPlane; }, 'TextureCamera3D.clipPlane');
    refuses(() => { lens.clear = new Color(1e40, 0, 0); }, 'TextureCamera3D.clear');
    lens.target = 'map';
    lens.order = -10;
    lens.active = false;
    lens.fovDegrees = 70;
    lens.near = 0.25;
    lens.far = 320;
    lens.clear = new Color(0.25, 0.5, 0.75);
    lens.layers = ['default', 'minimap'];
    lens.clipPlane = { point: new Vector3(1, 2, 3), normal: new Vector3(0, 0, -2) };
    const plane = lens.clipPlane;
    const clear = lens.clear;
    if (plane !== lens.clipPlane || clear !== lens.clear ||
        ![plane, plane.point, plane.normal, lens.clear].every(Object.isFrozen)) {
      throw new Error('The 3D camera must store frozen snapshots of the plane and colour.');
    }
    layer.name = 'minimap';
    this.scene.spawn({
      name: 'SpawnedLens',
      textureCamera3d: {
        target: 'portal-view',
        fovDegrees: 60,
        near: 0.5,
        far: 500,
        layers: ['portal'],
      },
      viewLayer: { name: 'portal' },
    });
  }
}

class Lens2D extends Component {
  override onStart(): void {
    const lens = this.get(TextureCamera2D);
    if (!lens || lens.target !== 'map' || lens.halfHeight !== 12 || lens.layers !== 'all') {
      throw new Error('The 2D texture camera fields did not reach the script.');
    }
    for (const field of ['halfHeight', 'clear', 'order', 'active', 'layers']) {
      refuses(() => new TextureCamera2D({ target: 'map', [field]: null } as unknown as TextureCamera2DOptions), `TextureCamera2D.${field}`);
    }
    refuses(() => { lens.halfHeight = 0; }, 'TextureCamera2D.halfHeight');
    refuses(() => { lens.clear = new Color(0, Number.NaN, 0); }, 'TextureCamera2D.clear');
    lens.target = 'portal-view';
    lens.order = 4;
    lens.active = false;
    lens.halfHeight = 20;
    lens.clear = 'sky';
    if (lens.clear !== 'sky') throw new Error('The 2D camera must keep a sky clear.');
    lens.clear = new Color(0.5, 0.25, 0.125, 1);
    const clear = lens.clear;
    if (clear !== lens.clear || !Object.isFrozen(clear)) {
      throw new Error('The 2D camera must store a frozen colour snapshot.');
    }
    lens.layers = ['minimap'];
    this.scene.spawn({ name: 'SpawnedMap', textureCamera2d: { target: 'map', halfHeight: 30 } });
  }
}


class ViewPrefabProbe extends Component {
  override onStart(): void {
    const root = this.scene.spawnPrefab('prefabs/view.pfb');
    const lens = root.get(TextureCamera3D);
    const layer = root.get(ViewLayer);
    const child = root.findChild('MapLens');
    const map = child?.get(TextureCamera2D);
    if (!lens || lens.target !== 'portal-view' || !layer || layer.name !== 'portal' ||
        !map || map.target !== 'map' || map.layers === 'all' || map.layers.join(',') !== 'default') {
      throw new Error('The view data of a new prefab did not reach the script.');
    }
    lens.layers = ['minimap'];
    layer.name = 'default';
    map.halfHeight = 24;
  }
}

registerComponents({ Lens3D, Lens2D, ViewPrefabProbe });
