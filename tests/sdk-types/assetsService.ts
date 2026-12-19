import { Assets } from 'phi-engine/assets';
import type { AssetsService } from 'phi-engine/assets';

const service: AssetsService = Assets;
service.preload([
  'assets/models/hero.glb',
  'assets/images/hero.png',
  'assets/sounds/step.wav',
  'assets/effects/hit-burst.vfx',
  'prefabs/room.pfb',
]);
export const ready: boolean = service.isReady('prefabs/room.pfb');

// @ts-expect-error Scenes are not asset or prefab paths.
service.preload(['scenes/main.scn']);
// @ts-expect-error The asset is not in phi-names.d.ts.
service.isReady('assets/images/unknown.png');
// @ts-expect-error Preload accepts files, not mesh labels.
service.preload(['assets/models/hero.glb#Mesh0/Primitive0']);
// @ts-expect-error The effect is not in phi-names.d.ts.
service.preload(['assets/effects/unknown.vfx']);
// @ts-expect-error The prefab is not in phi-names.d.ts.
service.preload(['prefabs/unknown.pfb']);

const load = service.state('assets/models/hero.glb');
export const reason: string | null = load.state === 'failed' ? load.reason : null;
// @ts-expect-error Only a failed load has a reason.
export const noReason: { readonly reason: string } = service.state('prefabs/room.pfb');
// @ts-expect-error The asset is not in phi-names.d.ts.
service.state('assets/images/unknown.png');
