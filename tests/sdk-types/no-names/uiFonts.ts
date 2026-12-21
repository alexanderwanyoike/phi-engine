import { Text } from 'phi-engine/ui';

export const engineText = new Text('Night 1', { font: null });
// @ts-expect-error Without phi-names.d.ts, no font path is valid.
export const projectText = new Text('Night 1', { font: 'fonts/Bangers-Regular.ttf' });
