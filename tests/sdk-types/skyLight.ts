import { Environment } from 'phi-engine/render';

Environment.set({ skyLightIntensity: 0.8, skyLightRotation: 0.5 });

// @ts-expect-error The runtime attachment is not part of the game API.
export const engineAttachment = Environment.attach;
