import { registerComponents } from "../../../../../sdk";
import { DataCounter } from "./DataCounter";

registerComponents({ DataCounter });

// Read the real data from Rust before the SDK uses it.
const host = globalThis as unknown as { __phiStep: (payload: string) => string };
const step = host.__phiStep;
host.__phiStep = (payload) => {
  const { new_entities } = JSON.parse(payload) as { new_entities: unknown[] };
  DataCounter.received += new_entities.length;
  return step(payload);
};
