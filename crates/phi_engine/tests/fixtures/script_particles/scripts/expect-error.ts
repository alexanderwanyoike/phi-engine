/** Throws unless `call` throws an error of the kind `kind` with exactly `message`. */
export function expectError(call: () => void, kind: typeof Error, message: string): void {
  try {
    call();
  } catch (error) {
    if (!(error instanceof kind) || error.message !== message) throw error;
    return;
  }
  throw new Error(`Expected ${kind.name}: ${message}`);
}
