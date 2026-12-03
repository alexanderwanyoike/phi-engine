import type { ComponentUi } from './ComponentUi';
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

  /** The elements in this element, in order. */
  protected readonly items: Element[] = [];

  private parentElement: Element | null = null;

  private ownerUi: ComponentUi | null = null;

  protected constructor(kind: ElementKind) {
    this.id = nextId;
    nextId += 1;
    this.kind = kind;
  }

  /** The element that holds this element, such as a row, or null. */
  get parent(): Element | null {
    return this.parentElement;
  }

  /** The elements in this element, in order. Phi sends them after this element. */
  get children(): readonly Element[] {
    return this.items;
  }

  /** The component interface that holds the tree of this element. @internal */
  get owner(): ComponentUi | null {
    return this.ownerUi;
  }

  /** @internal */
  setParent(parent: Element | null): void {
    this.parentElement = parent;
  }

  /** Gives this element and its descendants to a component interface. @internal */
  setOwner(owner: ComponentUi | null): void {
    this.ownerUi = owner;
    this.children.forEach((child) => child.setOwner(owner));
  }

  /** All the properties as Rust gets them. @internal */
  abstract wireProps(): Record<string, WireValue>;

  protected changed(): void {
    this.ownerUi?.changed(this);
  }
}
