import { cameraName } from './CameraValues';
import type { ViewLayerName } from './ViewLayerName';

/** The single view layer of an entity. */
export class ViewLayer {
  declare private readonly engineDataBrand: void;

  private currentName: ViewLayerName;

  constructor(name: ViewLayerName) {
    cameraName('ViewLayer.name', name, 'default');
    this.currentName = name;
  }

  get name(): ViewLayerName {
    return this.currentName;
  }

  set name(value: ViewLayerName) {
    cameraName('ViewLayer.name', value, 'default');
    this.currentName = value;
  }
}
