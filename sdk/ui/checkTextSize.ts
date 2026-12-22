import type { TextSize } from './TextSize';

const Tokens: readonly unknown[] = ['body', 'heading', 'title'] satisfies TextSize[];

/** Gives the size if it is a token or a letter height from 18 to 160. Rust makes the same checks. */
export function checkTextSize(property: string, size: unknown): TextSize | number {
  if (typeof size === 'number') {
    if (size >= 18 && size <= 160) return size;
    throw new RangeError(
      `${property} needs a letter height from 18 to 160 UI units, such as 24. It got ${size}.`,
    );
  }
  if (Tokens.includes(size)) return size as TextSize;
  throw new RangeError(
    `${property} needs body, heading, title or a letter height from 18 to 160 UI units, such as 24. It got ${JSON.stringify(size)}.`,
  );
}
