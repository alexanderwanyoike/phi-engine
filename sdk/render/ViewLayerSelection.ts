import type { ViewLayerName } from './ViewLayerName';

/** The project layers that a camera draws. */
export type ViewLayerSelection = readonly ViewLayerName[] | 'all';
