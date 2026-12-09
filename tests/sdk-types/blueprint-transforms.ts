import { Vector2, Vector3 } from 'phi-engine/math';
import { Transform2D, Transform3D, type SceneAccessor } from 'phi-engine/scene';

declare const scene: SceneAccessor;

scene.spawn({
  transform2d: { position: new Vector2(1, 2), scale: new Vector2(3, 4), rotation: 0.5 },
});
scene.spawn({ transform3d: { position: new Vector3(1, 2, 3), scale: new Vector3(4, 5, 6) } });
scene.spawn({ transform3d: { x: 1, z: 2, scaleY: 2 } });
scene.spawn({ transform2d: new Transform2D({ x: 2 }) });
class VectorOptions {
  get position(): Vector3 {
    return new Vector3(1, 2, 3);
  }
}
scene.spawn({ transform3d: new VectorOptions() });
scene.spawnPrefab('prefabs/room.pfb', { transform3d: new Transform3D({ x: 3 }) });
scene.spawnPrefab('prefabs/room.pfb', {
  transform3d: { position: new Vector3(1, 2, 3), scale: new Vector3(4, 5, 6) },
});

// @ts-expect-error A vector position and single coordinate cannot both be set.
scene.spawn({ transform3d: { position: new Vector3(1, 2, 3), x: 9 } });
// @ts-expect-error A vector scale and single scale cannot both be set.
scene.spawn({ transform2d: { scale: new Vector2(1, 2), scaleX: 3 } });
// @ts-expect-error Prefab transforms use the same position form.
scene.spawnPrefab('prefabs/room.pfb', { transform2d: { position: new Vector2(1, 2), y: 9 } });

// @ts-expect-error A transform option is data, not a transform method.
scene.spawn({ transform3d: { x: 2, translate: () => {} } });
