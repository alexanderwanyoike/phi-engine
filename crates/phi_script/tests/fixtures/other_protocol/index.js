// A runtime from a phi-engine package with another script protocol. After the first step it
// spawns an entity, which shows that the scripts still run.
let steps = 0;
globalThis.__phiStep = () => {
  steps += 1;
  if (steps === 1) return JSON.stringify([{ op: 'protocol', version: 999 }]);
  return JSON.stringify([{ op: 'spawn', local_id: -steps, name: 'still running' }]);
};
