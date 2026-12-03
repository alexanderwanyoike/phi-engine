import { registerComponents } from "phi-engine/scene";

registerComponents({});
// A phi-engine package of another script protocol sets another version.
(globalThis as { __phiProtocolVersion?: number }).__phiProtocolVersion = 999;
