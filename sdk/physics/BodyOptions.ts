export type BodyKind = 'static' | 'kinematic' | 'dynamic';

export interface BodyOptions {
  kind?: BodyKind;
  linearDamping?: number;
  angularDamping?: number;
  gravityScale?: number;
  ccd?: boolean;
  lockRotation?: boolean;
}

export const bodyOptionFields = Object.keys({
  kind: true,
  linearDamping: true,
  angularDamping: true,
  gravityScale: true,
  ccd: true,
  lockRotation: true,
} satisfies Record<keyof BodyOptions, true>) as (keyof BodyOptions)[];
