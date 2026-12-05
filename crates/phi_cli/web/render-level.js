/** @typedef {'full' | 'standard' | 'basic'} Level */
/** @typedef {{ isFallbackAdapter?: boolean, info?: { isFallbackAdapter?: boolean } }} BrowserAdapter */
/** @typedef {{ requestAdapter(options: { powerPreference: 'high-performance' }): Promise<BrowserAdapter | null> }} BrowserGpu */

/**
 * Yields the levels to try, without probing a lower level until it is needed.
 * @param {{
 *   linux: boolean,
 *   maximum: Level | null,
 *   fullOptIn?: boolean,
 *   hasWebGpu: () => Promise<boolean>,
 *   hasWebGl2: () => boolean,
 * }} options
 * @returns {AsyncGenerator<Level>}
 */
export async function* renderLevels({ linux, maximum, fullOptIn = false, hasWebGpu, hasWebGl2 }) {
  const allowFull = (!linux || fullOptIn) && maximum !== 'standard' && maximum !== 'basic';
  if (allowFull && (await hasWebGpu())) yield 'full';
  if (maximum !== 'basic' && hasWebGl2()) yield 'standard';
  yield 'basic';
}

/** @returns {Promise<boolean>} */
const hasWebGpu = async () => {
  try {
    const { gpu } = /** @type {Navigator & { gpu?: BrowserGpu }} */ (navigator);
    const adapter = await gpu?.requestAdapter({ powerPreference: 'high-performance' });
    return Boolean(adapter && !adapter.isFallbackAdapter && !adapter.info?.isFallbackAdapter);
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

/** @param {string} userAgent */
export const isDesktopLinux = (userAgent) =>
  userAgent.includes('Linux') && !userAgent.includes('Android');

/**
 * @param {string | null} projectLevel
 * @param {string | null} requested
 * @returns {Level | null}
 */
export const renderLevelCap = (projectLevel, requested) => {
  const restrictions = [projectLevel, requested];
  if (restrictions.includes('basic')) return 'basic';
  if (restrictions.includes('standard')) return 'standard';
  return null;
};

/**
 * @param {URLSearchParams} params
 * @param {string | null} projectLevel
 * @param {boolean} fullOptIn
 */
export const browserRenderLevels = (params, projectLevel = null, fullOptIn = false) => {
  const requested = params.get('level');
  return renderLevels({
    linux: isDesktopLinux(navigator.userAgent),
    maximum: renderLevelCap(projectLevel, requested),
    fullOptIn: fullOptIn || requested === 'full',
    hasWebGpu,
    hasWebGl2,
  });
};
