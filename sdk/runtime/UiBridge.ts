import { Button } from '../ui/Button';
import { Control } from '../ui/Control';
import type { Element } from '../ui/Element';
import type { UiEventWire } from './UiEventWire';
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

  /** The elements that came on the screen in this step, in order. */
  private created: Element[] = [];

  private readonly changedElements = new Set<Element>();

  /** The IDs that Rust has and must remove. */
  private removedIds: number[] = [];

  /** The properties that Rust has for each element. */
  private readonly sent = new Map<Element, Record<string, WireValue>>();

  /**
   * The elements that the last flush sent, with the properties that Rust had before it, or
   * undefined for a new element.
   */
  private lastFlush = new Map<Element, Record<string, WireValue> | undefined>();

  private lastRemovedIds: number[] = [];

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

  /**
   * Starts a step. If Rust could not read the commands of the last step, the next flush sends
   * them again.
   */
  begin(lastStepFailed: boolean): void {
    if (lastStepFailed) {
      this.removedIds = [...this.lastRemovedIds, ...this.removedIds];
      this.lastFlush.forEach((previous, element) => {
        if (previous === undefined) {
          this.sent.delete(element);
          this.created.push(element);
        } else {
          this.sent.set(element, previous);
          this.changedElements.add(element);
        }
      });
    }
    // A script error can end this step before the flush, so forget the last flush here.
    if (this.lastFlush.size > 0) this.lastFlush.clear();
    if (this.lastRemovedIds.length > 0) this.lastRemovedIds = [];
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

  /**
   * Gives each event to its element. An element that left the screen after Rust made the
   * event gets nothing.
   */
  dispatch(events: readonly UiEventWire[]): void {
    events.forEach((event) => {
      const element = [...this.sent.keys()].find((candidate) => candidate.id === event.id);
      if (element instanceof Button && event.kind === 'press') {
        element.press();
      } else if (element instanceof Control && event.kind === 'change') {
        element.change(event.value);
      }
    });
  }

  /** Forgets all elements, because Rust removes all of them at the end of the scene. */
  clear(): void {
    this.created = [];
    this.changedElements.clear();
    this.removedIds = [];
    this.sent.clear();
    this.lastFlush = new Map();
    this.lastRemovedIds = [];
  }

  /** Gives the commands for the changes since the last call. Removes come first, so an ID can come back. */
  flush(): UiCommand[] {
    if (
      this.removedIds.length === 0 &&
      this.created.length === 0 &&
      this.changedElements.size === 0
    ) {
      return [];
    }
    const commands: UiCommand[] = [];
    for (let i = 0; i < this.removedIds.length; i += 1) {
      commands.push({ op: 'ui_remove', id: this.removedIds[i] });
    }
    for (let i = 0; i < this.created.length; i += 1) {
      this.create(this.created[i], commands);
    }
    for (const element of this.changedElements) {
      this.update(element, commands);
    }
    this.lastRemovedIds = this.removedIds;
    this.created = [];
    this.changedElements.clear();
    this.removedIds = [];
    return commands;
  }

  private create(element: Element, commands: UiCommand[]): void {
    // A tree that left the screen in the same step has no owner.
    if (element.owner === null || this.sent.has(element)) return;
    // The create of the parent also creates its children, after the parent.
    if (element.parent !== null && !this.sent.has(element.parent)) return;
    const props = element.wireProps();
    commands.push({
      op: 'ui_create',
      id: element.id,
      parent: element.parent?.id ?? null,
      owner: element.owner.id,
      kind: element.kind,
      props,
    });
    this.lastFlush.set(element, undefined);
    this.sent.set(element, props);
    element.children.forEach((child) => this.create(child, commands));
  }

  private update(element: Element, commands: UiCommand[]): void {
    const last = this.sent.get(element);
    // Rust does not have the element yet, so its create command has the new values.
    if (!last) return;
    const props = element.wireProps();
    const changes: Record<string, WireValue> = {};
    let hasChange = false;
    const keys = Object.keys(props);
    for (let i = 0; i < keys.length; i += 1) {
      const key = keys[i];
      const value = props[key];
      if (!sameValue(value, last[key])) {
        changes[key] = value;
        hasChange = true;
      }
    }
    if (!hasChange) return;
    commands.push({ op: 'ui_update', id: element.id, props: changes });
    this.lastFlush.set(element, last);
    this.sent.set(element, props);
  }

  private forget(element: Element): void {
    this.sent.delete(element);
    this.changedElements.delete(element);
    element.children.forEach((child) => this.forget(child));
  }
}
