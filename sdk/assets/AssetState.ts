/** The load of a file or prefab at the start of a script step. Only a failed load has a reason. */
export type AssetState =
  | { readonly state: 'unknown' | 'loading' | 'ready' }
  | { readonly state: 'failed'; readonly reason: string };
