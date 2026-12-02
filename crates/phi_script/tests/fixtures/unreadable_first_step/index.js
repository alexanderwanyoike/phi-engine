// A runtime with the protocol version of Rust, whose first step has a command that Rust cannot
// read, as when a script sets a value to NaN. After the first step it spawns an entity, which
// shows that the scripts still run.
let steps = 0;
globalThis.__phiProtocolVersion = 1;
globalThis.__phiStep = () => {
  steps += 1;
  if (steps === 1) {
    return JSON.stringify([
      { op: 'protocol', version: 1 },
      { op: 'despawn', id: null },
    ]);
  }
  return JSON.stringify([{ op: 'spawn', local_id: -steps, name: 'still running' }]);
};
