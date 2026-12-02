import type { ComponentUi } from './ComponentUi';
import type { Container } from './Container';
import type { ElementKind } from './ElementKind';
import type { WireValue } from './WireValue';

let nextId = 1;

/**
 * The base of each interface element. Phi sends an element to Rust only after it is in a
 * layer that `this.ui` of a component holds. After that, Phi sends a property only when its
 * value changes.
 */
export abstract class Element {
  /** @internal */
  readonly id: number;

  /** @internal */
  readonly kind: ElementKind;

  private parentElement: Container | null = null;

  private ownerUi: ComponentUi | null = null;

  protected constructor(kind: ElementKind) {
    this.id = nextId;
    nextId += 1;
    this.kind = kind;
  }

  /** The row, column or layer that holds this element, or null. */
  get parent(): Container | null {
    return this.parentElement;
  }

  /** The component interface that holds the tree of this element. @internal */
  get owner(): ComponentUi | null {
    return this.ownerUi;
  }

  /** @internal */
  setParent(parent: Container | null): void {
    this.parentElement = parent;
  }

  /** Gives this element and its descendants to a component interface. @internal */
  setOwner(owner: ComponentUi | null): void {
    this.ownerUi = owner;
  }

  /** All the properties as Rust gets them. @internal */
  abstract wireProps(): Record<string, WireValue>;

  protected changed(): void {
    this.ownerUi?.changed(this);
  }
}
