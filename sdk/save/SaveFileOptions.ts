export interface SaveFileOptions<T extends object> {
  /** The version of the form of the data, from 1. */
  readonly version: number;
  /** The data of a slot with no save. */
  readonly defaults: T;
}
