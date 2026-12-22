import { replaceHalfCharacters } from './replaceHalfCharacters';

/** JSON.stringify writes half of a character as an escape, such as \ud83d. */
const HALF_CHARACTER_ESCAPE = /\\u[dD][89a-fA-F]/;

/**
 * Gives the JSON text of commands for Rust. Rust refuses the whole text for one half of a
 * character in it, so each half becomes U+FFFD.
 */
export function commandText(commands: readonly unknown[]): string {
  const text = JSON.stringify(commands);
  if (!HALF_CHARACTER_ESCAPE.test(text)) return text;
  return JSON.stringify(commands, (_key, value: unknown) =>
    typeof value === 'string' ? replaceHalfCharacters(value) : value,
  );
}
