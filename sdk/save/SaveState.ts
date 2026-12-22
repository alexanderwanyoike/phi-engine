/**
 * The state of a slot. After a `failed` save, the new data stays in memory until the game closes.
 */
export type SaveState =
  | { readonly state: 'new' | 'loaded' | 'upgraded' | 'recovered' | 'newer' | 'saving' | 'saved' }
  | { readonly state: 'failed'; readonly reason: string };
