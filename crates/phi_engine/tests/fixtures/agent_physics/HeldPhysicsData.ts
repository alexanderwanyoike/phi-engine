import {
  Body2D,
  Body3D,
  CharacterBody2D,
  CharacterBody3D,
  Collider2D,
  Collider3D,
} from "phi-engine/physics";
import type { Entity } from "phi-engine/scene";

/** The object that `get(Type)` gave, with one field for the agent and one for the script. */
export interface HeldPhysicsData {
  agentField(): number;
  setScriptField(value: number): void;
}

export type PhysicsDataName = "body" | "collider" | "character";

export const holdPhysicsData: Record<PhysicsDataName, (entity: Entity) => HeldPhysicsData | null> = {
  body: (entity) => {
    const body = entity.get(Body3D) ?? entity.get(Body2D);
    return body && {
      agentField: () => body.gravityScale,
      setScriptField: (value) => { body.linearDamping = value; },
    };
  },
  collider: (entity) => {
    const collider = entity.get(Collider3D) ?? entity.get(Collider2D);
    return collider && {
      agentField: () => collider.restitution,
      setScriptField: (value) => { collider.friction = value; },
    };
  },
  character: (entity) => {
    const character = entity.get(CharacterBody3D) ?? entity.get(CharacterBody2D);
    return character && {
      agentField: () => character.floorSnapLength,
      setScriptField: (value) => { character.maxStepHeight = value; },
    };
  },
};
