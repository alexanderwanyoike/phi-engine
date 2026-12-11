import { checkViewLayerName } from '../runtime/ViewNames';
import type { ViewLayerName } from './ViewLayerName';

/** The single view layer of an entity. */
export class ViewLayer {
  declare private readonly engineDataBrand: void;

  private currentName: ViewLayerName;

  constructor(name: ViewLayerName) {
    checkViewLayerName('ViewLayer.name', name);
    this.currentName = name;
  }

  get name(): ViewLayerName {
    return this.currentName;
  }

  set name(value: ViewLayerName) {
    checkViewLayerName('ViewLayer.name', value);
    this.currentName = value;
  }
}
