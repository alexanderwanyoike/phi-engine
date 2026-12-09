export function errorText(error: unknown): string {
  try {
    return String(error);
  } catch {
    return 'The thrown value cannot be converted to text.';
  }
}

/** A fatal step exception still carries the cleanup diagnostics that could not reach Rust. */
export function withCleanupErrors(error: unknown, reports: readonly string[]): Error {
  try {
    if (error instanceof Error) {
      const combined = new Error([error.message, ...reports].join('\n'));
      combined.name = error.name;
      combined.stack = error.stack;
      return combined;
    }
  } catch {
    // Script-defined error properties can themselves throw.
  }
  return new Error([errorText(error), ...reports].join('\n'));
}
