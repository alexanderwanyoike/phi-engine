import { Sprite2D } from 'phi-engine/scene';

const sprite = new Sprite2D();
sprite.image = null;
// @ts-expect-error Without phi-names.d.ts, no image path is valid.
sprite.image = 'assets/images/hero.png';

// @ts-expect-error Without phi-names.d.ts, no render texture name is valid.
sprite.image = { renderTexture: 'map' };
