/** @typedef {'full' | 'standard' | 'basic'} Level */
/** @typedef {{ requestAdapter(options: { powerPreference: 'high-performance' }): Promise<object | null> }} BrowserGpu */

/**
 * Yields the levels to try, without probing a lower level until it is needed.
 * @param {{
 *   linux: boolean,
 *   maximum: Level | null,
 *   hasWebGpu: () => Promise<boolean>,
 *   hasWebGl2: () => boolean,
 * }} options
 * @returns {AsyncGenerator<Level>}
 */
export async function* renderLevels({ linux, maximum, hasWebGpu, hasWebGl2 }) {
  const allowFull = maximum === 'full' || (maximum === null && !linux);
  if (allowFull && (await hasWebGpu())) yield 'full';
  if (maximum !== 'basic' && hasWebGl2()) yield 'standard';
  yield 'basic';
}

/** @returns {Promise<boolean>} */
const hasWebGpu = async () => {
  try {
    const { gpu } = /** @type {Navigator & { gpu?: BrowserGpu }} */ (navigator);
    return Boolean(await gpu?.requestAdapter({ powerPreference: 'high-performance' }));
  } catch {
    return false;
  }
};

const hasWebGl2 = () => {
  try {
    const options = /** @type {WebGLContextAttributes} */ ({ powerPreference: 'high-performance' });
    const context = document.createElement('canvas').getContext('webgl2', options);
    context?.getExtension('WEBGL_lose_context')?.loseContext();
    return context !== null;
  } catch {
    return false;
  }
};

/** @param {URLSearchParams} params */
export const browserRenderLevels = (params) => {
  const requested = params.get('level');
  const maximum =
    requested === 'full' || requested === 'standard' || requested === 'basic' ? requested : null;
  return renderLevels({
    linux: navigator.userAgent.includes('Linux'),
    maximum,
    hasWebGpu,
    hasWebGl2,
  });
};
