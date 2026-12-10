export type AssetStateWire = { path: string } & (
  { state: 'loading' | 'ready' } | { state: 'failed'; error: string }
);
