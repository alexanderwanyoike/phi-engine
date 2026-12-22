/** With the `u` flag, a surrogate matches only when it is not in a pair. */
const HALF_CHARACTERS = /[\uD800-\uDFFF]/gu;

/** Rust refuses a command whose text has half of a character, such as half of an emoji. */
export function replaceHalfCharacters(text: string): string {
  return text.replace(HALF_CHARACTERS, '\uFFFD');
}
