export function check(ok: boolean, text: string): void {
  if (!ok) throw new Error(`The check failed: ${text}`);
}

/** The call throws a `RangeError` or a `TypeError` with exactly this text. */
export function refuses(action: () => unknown, message: string): void {
  try {
    action();
  } catch (error) {
    if ((error instanceof RangeError || error instanceof TypeError) && error.message === message) {
      return;
    }
    throw error;
  }
  throw new Error(`No error came, but the check needs: ${message}`);
}

/** A cast that gives a value which TypeScript refuses. */
export function untyped<T>(value: unknown): T {
  return value as T;
}
