globalThis.__phiProtocolVersion = 28;
let sent = false;
globalThis.__phiStep = () => {
  if (sent) return '[]';
  sent = true;
  return JSON.stringify([
    { op: 'preload', paths: ['assets/images/fixture.png', 'prefabs/missing.pfb'] },
    { op: 'set_camera_2d', x: 3, y: 0 },
  ]);
};
