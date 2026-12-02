import { Group } from './Group';
import type { ContainerOptions } from './ContainerOptions';
import type { Element } from './Element';

/** Puts its children from top to bottom. */
export class Column extends Group {
  constructor(options: ContainerOptions = {}, children: readonly Element[] = []) {
    super('column', options, children);
  }
}
