import type { SaveFile } from './SaveFile';
import type { SaveFileOptions } from './SaveFileOptions';

export interface SaveFileService {
  /** The `main` slot of a save. A call with the same name needs the same options. */
  define<T extends object>(name: string, options: SaveFileOptions<T>): SaveFile<T>;
}
