import { Camera } from 'phi-engine/render';
import { Quaternion, Vector3 } from 'phi-engine/math';

Camera.set2D(3, 4, { halfHeight: 12, layers: ['default', 'minimap'] });
Camera.set3D(Vector3.Zero, new Vector3(0, 0, -1), { fovDegrees: 60, layers: ['portal'] });
Camera.set2D(3, 4, 12);
Camera.set3D(Vector3.Zero, new Vector3(0, 0, -1), 60);

const eye = Camera.main3D;
export const rotation = Quaternion.lookRotation(eye.target.sub(eye.position), eye.up);
export const halfHeight = Camera.main2D.halfHeight;

// @ts-expect-error A misspelt layer is not in phi.toml.
Camera.set2D(3, 4, { layers: ['poratl'] });
// @ts-expect-error A camera snapshot is read-only.
eye.fovDegrees = 20;
// @ts-expect-error A camera snapshot position is read-only.
eye.position.x = 20;
