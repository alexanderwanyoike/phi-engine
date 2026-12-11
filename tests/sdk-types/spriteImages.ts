import {
  Sprite2D,
  type EntityBlueprint,
  type ImageFilter,
  type ImageRegion,
} from 'phi-engine/scene';

const sprite = new Sprite2D();
const region: ImageRegion = { x: 0, y: 0, width: 16, height: 16 };
const filter: ImageFilter = 'pixelated';
sprite.image = 'assets/images/hero.png';
sprite.region = region;
sprite.filter = filter;
sprite.region = null;
sprite.image = null;
sprite.image = { renderTexture: 'map' };

// @ts-expect-error A misspelt target name is not in phi.toml.
sprite.image = { renderTexture: 'mapp' };

export const blueprint: EntityBlueprint = {
  sprite2d: { image: 'assets/images/hero.png', region, filter },
};

// @ts-expect-error A sound path is not an image path.
sprite.image = 'assets/sounds/step.wav';
// @ts-expect-error The path is not in the names file.
sprite.image = 'assets/images/missing.png';
// @ts-expect-error A model label is not an image path.
sprite.image = 'assets/models/hero.glb#Mesh0/Primitive0';
// @ts-expect-error The filter has only two values.
sprite.filter = 'linear';
// @ts-expect-error A region needs a height.
sprite.region = { x: 0, y: 0, width: 16 };
// @ts-expect-error A spawn uses the same typed image path.
export const wrongBlueprint: EntityBlueprint = { sprite2d: { image: 'assets/sounds/step.wav' } };

// @ts-expect-error Engine snapshot hydration is not a game API.
export type SnapshotFactory = typeof Sprite2D.fromSnapshot;
