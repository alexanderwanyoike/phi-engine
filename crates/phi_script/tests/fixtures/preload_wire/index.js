globalThis.__phiProtocolVersion = 32;
let requested = false;
globalThis.__phiStep = (json) => {
  const payload = JSON.parse(json);
  if (!requested && payload.phase === 'fixed_update') {
    requested = true;
    return JSON.stringify([{ op: 'preload', paths: ['assets/images/fixture.png'] }]);
  }
  return '[]';
};
