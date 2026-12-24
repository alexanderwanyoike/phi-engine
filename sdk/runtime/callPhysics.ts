type WireResponse<T> = { Ok: T } | { Err: string };
type PhysicsGlobal = typeof globalThis & { __phiPhysics?: (request: string) => string };

export function callPhysics<T>(call: string, dimension: '2d' | '3d', request: object): T {
  const query = (globalThis as PhysicsGlobal).__phiPhysics;
  if (!query) throw new Error(`${call} needs an active physics script phase.`);
  const result = JSON.parse(query(JSON.stringify({ [dimension]: request }))) as WireResponse<T>;
  if ('Err' in result) throw new Error(result.Err);
  return result.Ok;
}
