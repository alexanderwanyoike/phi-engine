// A runtime from a phi-engine package with another script protocol. Each step spawns an
// entity, which shows that the scripts still run.
let steps = 0;
globalThis.__phiProtocolVersion = 999;
globalThis.__phiStep = () => {
  steps += 1;
  return JSON.stringify([{ op: 'spawn', local_id: -steps, name: 'still running' }]);
};
