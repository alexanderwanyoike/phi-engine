/**
 * One escape of the JSON text: half of a character, or a backslash and the character after it.
 * JSON.stringify writes only half of a character as \udXXX, and a full pair as it is.
 */
const ESCAPE = /\\(?:u[dD][89a-fA-F][0-9a-fA-F]{2}|[^])/g;

/**
 * Gives the JSON text of commands for Rust. Rust refuses the whole text for one half of a
 * character in it, also in a key, so each half becomes U+FFFD.
 */
export function commandText(commands: readonly unknown[]): string {
  return JSON.stringify(commands).replace(ESCAPE, (escape) =>
    escape.length > 2 ? '\uFFFD' : escape,
  );
}
