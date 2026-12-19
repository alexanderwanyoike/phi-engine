import { Camera } from 'phi-engine/render';
import { Quaternion, Vector3 } from 'phi-engine/math';

Camera.set2D(3, 4, { halfHeight: 12, layers: ['default', 'minimap'] });
Camera.set3D(Vector3.Zero, new Vector3(0, 0, -1), { fovDegrees: 60, layers: ['portal'] });
// @ts-expect-error The half-height belongs in the options.
Camera.set2D(3, 4, 12);
// @ts-expect-error The field of view belongs in the options.
Camera.set3D(Vector3.Zero, new Vector3(0, 0, -1), 60);

const eye = Camera.main3D;
export const rotation = Quaternion.lookRotation(eye.target.sub(eye.position), eye.up);
export const { halfHeight } = Camera.main2D;

// @ts-expect-error A misspelt layer is not in phi.toml.
Camera.set2D(3, 4, { layers: ['poratl'] });
// @ts-expect-error A camera snapshot is read-only.
eye.fovDegrees = 20;
// @ts-expect-error A camera snapshot position is read-only.
eye.position.x = 20;

const background = Camera.main2D.clear;
export const clearRed = background === 'sky' ? 0 : background.r;
// @ts-expect-error The 2D background is in clear.
export const oldCamera: { clearColor: unknown } = Camera.main2D;
