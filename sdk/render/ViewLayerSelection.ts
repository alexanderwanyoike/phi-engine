import type { ViewLayerName } from './ViewLayerName';

/** All project view layers, or a list of their names. */
export type ViewLayerSelection = readonly ViewLayerName[] | 'all';
