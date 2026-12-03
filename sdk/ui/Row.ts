import { Group } from './Group';
import type { ContainerOptions } from './ContainerOptions';
import type { Element } from './Element';

/** Puts its children from left to right. */
export class Row extends Group {
  constructor(options: ContainerOptions = {}, children: readonly Element[] = []) {
    super('row', options, children);
  }
}
