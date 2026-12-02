// A runtime from a phi-engine package with another script protocol. Its step cannot read the
// step data of this phi, so each step throws before it returns.
globalThis.__phiProtocolVersion = 999;
globalThis.__phiStep = () => {
  throw new TypeError('This runtime cannot read the step data');
};
