import { describeOption } from './describeOption';

const MAX_LENGTH = 64;

/** Rust makes the same checks, because the name is also the name of a file. */
export function checkSaveName(call: string, name: unknown, example: string): void {
  if (typeof name !== 'string' || !/^[A-Za-z0-9_-]+$/.test(name)) {
    const got = typeof name === 'string' ? `'${name}'` : describeOption(name);
    throw new Error(
      `${call} needs a name with letters, digits, - and _, such as '${example}'. It got ${got}.`,
    );
  }
  if (name.length > MAX_LENGTH) {
    throw new Error(
      `${call} needs a name with at most ${MAX_LENGTH} characters. It got ${name.length} characters.`,
    );
  }
  if (/^(con|prn|aux|nul|(com|lpt)[0-9])$/i.test(name)) {
    throw new Error(
      `${call} cannot use the name '${name}', because it is the name of a device on Windows. Use a different name, such as '${example}'.`,
    );
  }
}
