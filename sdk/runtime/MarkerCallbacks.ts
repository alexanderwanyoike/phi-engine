import type { ModelPath } from '../assets/ModelPath';
import type { Component } from '../scene/Component';
import type { Entity } from '../scene/Entity';
import type { MarkerEventWire } from './AnimationWire';

/** A marker event with the names of the step data. `Animator.onMarker` gives it the game types. */
export interface RuntimeMarkerEvent {
  readonly name: string;
  readonly clip: string;
  readonly clipFile: ModelPath;
  readonly layer: string | null;
  readonly time: number;
  readonly weight: number;
}

export type MarkerCallback = (marker: RuntimeMarkerEvent) => void;

type CallHook = (owner: Component, run: () => void) => void;

type IsLeaving = (entity: Entity) => boolean;

interface AnimatorCallbacks {
  readonly animator: Entity;
  /** The callbacks of each name by owner, in the order of registration. */
  readonly names: Map<string, Map<Component, MarkerCallback>>;
}

/** The callbacks of one animator at the start of a phase. */
interface CallbackList {
  readonly animator: Entity;
  readonly names: Map<string, [Component, MarkerCallback][]>;
}

function markerEvent(event: MarkerEventWire): RuntimeMarkerEvent {
  return Object.freeze({
    name: event.name,
    clip: event.clip,
    clipFile: event.clip_file as ModelPath,
    layer: event.layer,
    time: event.time,
    weight: event.weight,
  });
}

/** The onMarker callbacks by animator entity, marker name and owner component. */
export class MarkerCallbacks {
  readonly #animators = new Map<number, AnimatorCallbacks>();

  /** A new callback of the same owner and name replaces the old one in its place. */
  add(animator: Entity, name: string, owner: Component, callback: MarkerCallback): void {
    let entry = this.#animators.get(animator.id);
    if (!entry) {
      entry = { animator, names: new Map() };
      this.#animators.set(animator.id, entry);
    }
    let owners = entry.names.get(name);
    if (!owners) {
      owners = new Map();
      entry.names.set(name, owners);
    }
    owners.set(owner, callback);
  }

  /** Runs after the onDestroy() of the owner. */
  removeOwner(owner: Component): void {
    for (const { names } of this.#animators.values()) {
      for (const [name, owners] of names) {
        owners.delete(owner);
        if (owners.size === 0) names.delete(name);
      }
    }
  }

  /** Runs when the animator entity leaves the script world. */
  removeAnimator(id: number): void {
    this.#animators.delete(id);
  }

  /**
   * Calls the callbacks of each event in the order of the events, each through its owner. The
   * callbacks are those at the start of the phase, as a component added in a hook waits for the
   * next phase. An owner or animator that is leaving the script world gets no more calls.
   */
  dispatch(events: readonly MarkerEventWire[], callHook: CallHook, isLeaving: IsLeaving): void {
    const snapshot = this.#snapshot();
    for (const event of events) {
      const entry = snapshot.get(event.id);
      const callbacks = entry?.names.get(event.name);
      if (entry && callbacks) {
        const marker = markerEvent(event);
        for (const [owner, callback] of callbacks) {
          if (isLeaving(entry.animator)) break;
          if (!isLeaving(owner.entity)) callHook(owner, () => callback(marker));
        }
      }
    }
  }

  #snapshot(): Map<number, CallbackList> {
    return new Map(
      [...this.#animators].map(([id, { animator, names }]) => [
        id,
        {
          animator,
          names: new Map([...names].map(([name, owners]) => [name, [...owners]])),
        },
      ]),
    );
  }
}
