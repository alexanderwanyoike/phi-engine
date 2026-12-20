import type { MarkerEvent } from '../animation/MarkerEvent';
import type { ModelPath } from '../assets/ModelPath';
import type { Component } from '../scene/Component';
import type { MarkerEventWire } from './AnimationWire';

export type MarkerCallback = (marker: MarkerEvent<string>) => void;

type CallHook = (owner: Component, run: () => void) => void;

function markerEvent(event: MarkerEventWire): MarkerEvent<string> {
  return Object.freeze({
    name: event.name,
    clip: event.clip,
    clipFile: event.clip_file as ModelPath,
    layer: event.layer,
    time: event.time,
    weight: event.weight,
  });
}

/** The onMarker callbacks by animator entity id, marker name and owner component. */
export class MarkerCallbacks {
  readonly #callbacks = new Map<number, Map<string, Map<Component, MarkerCallback>>>();

  /** A new callback of the same owner and name replaces the old one. */
  add(animator: number, name: string, owner: Component, callback: MarkerCallback): void {
    let names = this.#callbacks.get(animator);
    if (!names) {
      names = new Map();
      this.#callbacks.set(animator, names);
    }
    let owners = names.get(name);
    if (!owners) {
      owners = new Map();
      names.set(name, owners);
    }
    owners.set(owner, callback);
  }

  /** Calls the callbacks of each event in the order of the events, each through its owner. */
  dispatch(events: readonly MarkerEventWire[], callHook: CallHook): void {
    for (const event of events) {
      const owners = this.#callbacks.get(event.id)?.get(event.name);
      if (owners) {
        const marker = markerEvent(event);
        for (const [owner, callback] of owners) callHook(owner, () => callback(marker));
      }
    }
  }
}
