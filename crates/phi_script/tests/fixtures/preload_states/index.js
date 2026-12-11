globalThis.__phiProtocolVersion = 31;
const path = 'assets/images/fixture.png';
let loadingAccepted = false;
let readyFailed = false;
let readyAccepted = false;
globalThis.__phiStep = (json) => {
  const payload = JSON.parse(json);
  const state = payload.asset_states.find((asset) => asset.path === path)?.state;
  if (!loadingAccepted) {
    if (state !== 'loading') throw new Error('The first step must see loading');
    loadingAccepted = true;
    return JSON.stringify([{ op: 'set_camera_2d', x: 1, y: 0 }]);
  }
  if (state === 'ready' && !readyFailed) {
    readyFailed = true;
    throw new Error('Reject the first ready step');
  }
  if (readyFailed && !readyAccepted) {
    if (state !== 'ready') throw new Error('Resend a state from a failed step');
    readyAccepted = true;
    return JSON.stringify([{ op: 'set_camera_2d', x: 2, y: 0 }]);
  }
  if (state !== undefined) throw new Error('Do not repeat an accepted state');
  return '[]';
};
