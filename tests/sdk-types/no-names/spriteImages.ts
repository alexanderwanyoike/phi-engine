import { Sprite2D } from 'phi-engine/scene';

const sprite = new Sprite2D();
sprite.image = null;
// @ts-expect-error Without phi-names.d.ts, no image path is valid.
sprite.image = 'assets/images/hero.png';
