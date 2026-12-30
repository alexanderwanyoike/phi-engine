/** How many times each entity was in `entity_updates`, in all phases. */
const counts = new Map<number, number>();

export function updateCount(id: number): number {
  return counts.get(id) ?? 0;
}

/** Reads the step data before the runtime, so a script can see what Rust sent. */
export function countUpdates(): void {
  const host = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
  const step = host.__phiStep;
  host.__phiStep = (payload) => {
    const { entity_updates: updates } = JSON.parse(payload) as {
      entity_updates?: { id: number }[];
    };
    for (const { id } of updates ?? []) counts.set(id, updateCount(id) + 1);
    return step(payload);
  };
}
