import { Element } from './Element';
import type { ComponentUi } from './ComponentUi';
import type { ElementKind } from './ElementKind';

/** An element that holds other elements: a layer, a row or a column. */
export abstract class Container extends Element {
  private readonly items: Element[] = [];

  protected constructor(kind: ElementKind, children: readonly Element[]) {
    super(kind);
    children.forEach((child) => this.add(child));
  }

  /** The children in the order they were added. */
  get children(): readonly Element[] {
    return this.items;
  }

  /** Adds a child after the other children, and returns it. */
  add<T extends Element>(child: T): T {
    if (child.kind === 'layer') {
      throw new Error('A layer cannot be in another element. Add it with this.ui.add().');
    }
    if (child.parent !== null) {
      throw new Error(`Element ${child.id} is already in a ${child.parent.kind}.`);
    }
    child.setParent(this);
    this.items.push(child);
    if (this.owner) {
      child.setOwner(this.owner);
      this.owner.added(child);
    }
    return child;
  }

  /** Removes a child and its children. */
  remove(child: Element): void {
    const index = this.items.indexOf(child);
    if (index < 0) {
      throw new Error(`Element ${child.id} is not a child of this ${this.kind}.`);
    }
    this.items.splice(index, 1);
    this.owner?.removed(child);
    child.setOwner(null);
    child.setParent(null);
  }

  /** @internal */
  override setOwner(owner: ComponentUi | null): void {
    super.setOwner(owner);
    this.items.forEach((child) => child.setOwner(owner));
  }
}
