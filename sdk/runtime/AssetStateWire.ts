export interface AssetStateWire {
  path: string;
  state: 'loading' | 'ready' | 'failed';
}
