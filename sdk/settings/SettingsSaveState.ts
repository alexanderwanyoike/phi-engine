/**
 * The state of the last save of the settings in this run. It is `none` before the first save.
 * After a `failed` save, the new settings stay in this run, but the next start does not have them.
 */
export type SettingsSaveState =
  | { readonly state: 'none' | 'saving' | 'saved' }
  | { readonly state: 'failed'; readonly reason: string };
