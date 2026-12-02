// A runtime from a phi-engine package that is older than the script protocol version.
globalThis.__phiStep = () => JSON.stringify([{ op: 'spawn', local_id: -1, name: 'still running' }]);
