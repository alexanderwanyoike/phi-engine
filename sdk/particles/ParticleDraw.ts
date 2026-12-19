/** The quad of each particle. */
export type ParticleDraw =
  | { readonly kind: 'billboard' }
  | { readonly kind: 'velocity'; readonly stretch?: number }
  | { readonly kind: 'flat' }
  | { readonly kind: 'ribbon' };
