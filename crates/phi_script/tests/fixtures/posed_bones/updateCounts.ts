/** How many times each entity was in `entity_updates`, in all phases. */
const updates = new Map<number, number>();

/** How many 3D transforms of each entity the scripts sent in `sync_entity`, in all phases. */
const syncs = new Map<number, number>();

export function updateCount(id: number): number {
  return updates.get(id) ?? 0;
}

export function syncCount(id: number): number {
  return syncs.get(id) ?? 0;
}

/** Reads the step data and the commands around the runtime, so a script can see what went across. */
export function countUpdates(): void {
  const host = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
  const step = host.__phiStep;
  host.__phiStep = (payload) => {
    const { entity_updates: sent } = JSON.parse(payload) as {
      entity_updates?: { id: number }[];
    };
    for (const { id } of sent ?? []) updates.set(id, updateCount(id) + 1);
    const commands = step(payload);
    for (const command of JSON.parse(commands) as { op: string; id?: number; transform3d?: object }[]) {
      if (command.op === "sync_entity" && command.id !== undefined && command.transform3d) {
        syncs.set(command.id, syncCount(command.id) + 1);
      }
    }
    return commands;
  };
}
