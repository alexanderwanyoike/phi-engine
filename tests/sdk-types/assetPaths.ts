import type { AssetPath, ImagePath, MeshPath, ModelPath, SoundPath } from 'phi-engine/assets';

export const model: ModelPath = 'assets/models/hero.glb';
export const image: ImagePath = 'assets/images/hero.png';
export const sound: SoundPath = 'assets/sounds/step.wav';
export const mesh: MeshPath = 'assets/models/hero.glb#Mesh2/Primitive1';
export const files: AssetPath[] = [model, image, sound];

// @ts-expect-error A sound path is not an image path.
export const wrongImage: ImagePath = sound;
// @ts-expect-error An image path is not a model path.
export const wrongModel: ModelPath = image;
// @ts-expect-error A model path is not a sound path.
export const wrongSound: SoundPath = model;
// @ts-expect-error This model is not in phi-names.d.ts.
export const unknownMesh: MeshPath = 'assets/models/other.glb#Mesh0/Primitive0';
// @ts-expect-error A mesh path needs a mesh and a primitive number.
export const wrongLabel: MeshPath = 'assets/models/hero.glb#Scene0';
// @ts-expect-error Assets names refer to files, not labelled parts.
export const labelledAsset: AssetPath = mesh;
// @ts-expect-error This asset is not in phi-names.d.ts.
export const unknownAsset: AssetPath = 'assets/images/unknown.png';
