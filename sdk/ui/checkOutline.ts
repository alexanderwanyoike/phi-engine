import { finiteColor } from './finiteColor';
import type { TextOutline } from './TextOutline';

/** Gives a frozen copy of the outline if its width and colour are valid. Rust makes the same checks. */
export function checkOutline(property: string, outline: TextOutline | null): TextOutline | null {
  if (outline === null) return null;
  if (typeof outline !== 'object' || typeof outline.color !== 'object') {
    throw new TypeError(
      `${property} needs a width and a color, such as { width: 4, color: INK }, or null.`,
    );
  }
  const { width } = outline;
  if (!(width > 0 && width <= 16)) {
    throw new RangeError(
      `${property} width needs a value above 0 and up to 16 UI units, such as 4. It got ${width}.`,
    );
  }
  return Object.freeze({
    width,
    color: Object.freeze(finiteColor(`${property}.color`, outline.color)),
  });
}
