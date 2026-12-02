import { Container } from '../ui/Container';
import type { Element } from '../ui/Element';
import type { WireValue } from '../ui/WireValue';
import type { UiCommand } from './UiCommand';
import type { Viewport } from '../ui/Viewport';
import type { ViewportWire } from './ViewportWire';

function sameValue(a: WireValue | undefined, b: WireValue | undefined): boolean {
  if (Array.isArray(a) && Array.isArray(b)) {
    return a.length === b.length && a.every((item, index) => item === b[index]);
  }
  return a === b;
}

/**
 * The interface side of each step. It keeps the viewport that Rust gives, and collects the
 * changes to the elements in one step, and makes the fewest commands for them.
 * It compares each element with the properties that Rust has, so a value that changes and
 * then changes back sends nothing.
 */
export class UiBridge {
  private nextOwnerId = 1;

  private currentViewport: Viewport = { width: 1920, height: 1080, scale: 1, textScale: 1 };

  /** The roots of the trees that came on the screen in this step, in order. */
  private created: Element[] = [];

  private readonly changedElements = new Set<Element>();

  /** The IDs that Rust has and must remove. */
  private removedIds: number[] = [];

  /** The properties that Rust has for each element. */
  private readonly sent = new Map<Element, Record<string, WireValue>>();

  get viewport(): Viewport {
    return this.currentViewport;
  }

  sync(viewport: ViewportWire): void {
    this.currentViewport = {
      width: viewport.width,
      height: viewport.height,
      scale: viewport.scale,
      textScale: viewport.text_scale,
    };
  }

  newOwnerId(): number {
    const id = this.nextOwnerId;
    this.nextOwnerId += 1;
    return id;
  }

  added(element: Element): void {
    this.created.push(element);
  }

  changed(element: Element): void {
    this.changedElements.add(element);
  }

  removed(element: Element): void {
    if (this.sent.has(element)) {
      this.removedIds.push(element.id);
    }
    this.forget(element);
  }

  /** Gives the commands for the changes since the last call. Removes come first, so an ID can come back. */
  flush(): UiCommand[] {
    const commands: UiCommand[] = this.removedIds.map((id) => ({ op: 'ui_remove', id }));
    this.created.forEach((element) => this.create(element, commands));
    this.changedElements.forEach((element) => this.update(element, commands));
    this.created = [];
    this.changedElements.clear();
    this.removedIds = [];
    return commands;
  }

  private create(element: Element, commands: UiCommand[]): void {
    // A tree that left the screen in the same step has no owner.
    if (element.owner === null || this.sent.has(element)) return;
    const props = element.wireProps();
    commands.push({
      op: 'ui_create',
      id: element.id,
      parent: element.parent?.id ?? null,
      owner: element.owner.id,
      kind: element.kind,
      props,
    });
    this.sent.set(element, props);
    if (element instanceof Container) {
      element.children.forEach((child) => this.create(child, commands));
    }
  }

  private update(element: Element, commands: UiCommand[]): void {
    const last = this.sent.get(element);
    // Rust does not have the element yet, so its create command has the new values.
    if (!last) return;
    const props = element.wireProps();
    const changes = Object.fromEntries(
      Object.entries(props).filter(([key, value]) => !sameValue(value, last[key])),
    );
    if (Object.keys(changes).length === 0) return;
    commands.push({ op: 'ui_update', id: element.id, props: changes });
    this.sent.set(element, props);
  }

  private forget(element: Element): void {
    this.sent.delete(element);
    this.changedElements.delete(element);
    if (element instanceof Container) {
      element.children.forEach((child) => this.forget(child));
    }
  }
}
