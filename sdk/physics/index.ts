export { Physics } from './Physics';
export { Physics2D } from './Physics2D';
export { Body2D } from './Body2D';
export {
  Body3D,
  /** @deprecated Use `Body3D`. The next minor release removes this name. */
  Body3D as Body,
} from './Body3D';
export type { BodyKind, BodyOptions } from './BodyOptions';
export { Collider2D, type Collider2DOptions } from './Collider2D';
export { Collider3D, type Collider3DOptions } from './Collider3D';
export type { ColliderShape2D } from './ColliderShape2D';
export type { ColliderShape3D } from './ColliderShape3D';
export { ClothPiece } from './ClothPiece';
export type { ClothName } from './ClothName';
export type { ClothPatch } from './ClothPatch';
export { PhysicsRig } from './PhysicsRig';
export type { PhysicsRigKey } from './PhysicsRigKey';
export type { RagdollState } from './RagdollState';
export type { StartRagdollOptions, StopRagdollOptions } from './RagdollOptions';
export { Joint2D } from './Joint2D';
export { Joint3D } from './Joint3D';
export type { Joint2DOptions, Joint3DOptions, JointKind, JointLimits } from './JointOptions';
export { CharacterBody2D } from './CharacterBody2D';
export { CharacterBody3D } from './CharacterBody3D';
export type { CharacterBodyOptions, MotionMode } from './CharacterBodyOptions';
export type { ColliderOptions } from './ColliderOptions';
export type { PhysicsService } from './PhysicsService';
export type { Physics2DService } from './Physics2DService';
export type { LayerName } from './LayerName';
export type { ColliderLayerOptions } from './ColliderLayerOptions';
export type { RayHit } from './RayHit';
export type { RayHit2D } from './RayHit2D';
export type { RayOptions } from './RayOptions';

export type { SlideCollision2D } from './SlideCollision2D';
export type { SlideCollision3D } from './SlideCollision3D';
export type { ShapeHit } from './ShapeHit';
export type { ShapeHit2D } from './ShapeHit2D';
