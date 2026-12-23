import { browserRenderLevels, isDesktopLinux, renderLevelCap } from './render-level.js';

/** @typedef {import('./phi_web.js').ErrorKind} ErrorKind */
/** @typedef {import('./phi_web.js').GameError} GameError */
/** @typedef {import('./phi_web.js').GameHandle} GameHandle */
/** @typedef {import('./phi_web.js').GameFiles} GameFiles */
/** @typedef {import('./render-level.js').Level} Level */
/** @typedef {typeof import('./phi_web.js')} WebEngine */
/** @typedef {{ bindings: string, wasm: string }} EngineFiles */
/** @typedef {{ path: string, size: number, kind?: "scene" | "prefab" | "font" }} ListedFile */
/** @typedef {Pick<Progress, 'add'>} DownloadProgress */

/** The folder of the project files in the build. */
const GAME_FOLDER = 'game/';
const ENGINE_BINDINGS = 'phi_web.js';
const ENGINE_FILE = 'phi_web_bg.wasm';
const WEBGPU_SETTING = 'phi.enableWebGpu';
/** The page runs these in order, before the start, because the policy forbids eval. */
const SCRIPT_FILES = [`${GAME_FOLDER}shim.js`, `${GAME_FOLDER}scripts.js`];

const RELOAD_HELP =
  'Reload the page to start the game again. If the error stays, tell the developer of the game.';

/** @type {Record<ErrorKind, { title: string, help: string }>} */
const ERROR_TEXT = {
  'missing-file': {
    title: 'A game file is missing',
    help: `The game cannot load this file. ${RELOAD_HELP}`,
  },
  'no-graphics': {
    title: 'This browser could not start graphics',
    help: RELOAD_HELP,
  },
  script: { title: 'A game script stopped with an error', help: RELOAD_HELP },
  engine: { title: 'The engine stopped with an error', help: RELOAD_HELP },
};

/**
 * @template {HTMLElement} T
 * @param {string} id
 * @param {new () => T} type
 * @returns {T}
 */
const byId = (id, type) => {
  const element = document.getElementById(id);
  if (!(element instanceof type)) {
    throw new Error(`index.html has no ${type.name} with the id ${id}`);
  }
  return element;
};

const page = {
  canvas: byId('game', HTMLCanvasElement),
  start: byId('start', HTMLElement),
  play: byId('play', HTMLButtonElement),
  webGpuSetting: byId('webgpu-setting', HTMLLabelElement),
  webGpu: byId('webgpu', HTMLInputElement),
  controls: byId('controls', HTMLTableElement),
  noPointer: byId('no-pointer', HTMLParagraphElement),
  loading: byId('loading', HTMLElement),
  progress: byId('progress', HTMLProgressElement),
  bytes: byId('bytes', HTMLParagraphElement),
  error: byId('error', HTMLElement),
  errorTitle: byId('error-title', HTMLHeadingElement),
  errorHelp: byId('error-help', HTMLParagraphElement),
  errorMessage: byId('error-message', HTMLParagraphElement),
  reload: byId('reload', HTMLButtonElement),
};

const params = new URLSearchParams(window.location.search);
const projectLevel = page.start.dataset.renderLevel ?? null;

/**
 * @param {ErrorKind} kind
 * @param {string} message
 * @returns {GameError}
 */
const gameError = (kind, message) => Object.assign(new Error(message), { kind });

/**
 * @param {unknown} error
 * @returns {GameError}
 */
const asGameError = (error) => {
  if (error instanceof Error && 'kind' in error && typeof error.kind === 'string') {
    const { kind } = error;
    if (Object.hasOwn(ERROR_TEXT, kind)) {
      return gameError(/** @type {ErrorKind} */ (kind), error.message);
    }
  }
  return gameError('engine', error instanceof Error ? error.message : String(error));
};

/**
 * Shows the error over the last frame of the game, or over the screenshot before the start.
 *
 * @param {GameError} error
 */
const showError = (error) => {
  const text = ERROR_TEXT[error.kind];
  page.start.hidden = true;
  page.loading.hidden = true;
  page.errorTitle.textContent = text.title;
  page.errorHelp.textContent = text.help;
  page.errorMessage.textContent = error.message;
  page.error.hidden = false;
  page.reload.focus();
};

/** @param {number} bytes */
const megabytes = (bytes) => `${(bytes / 1_000_000).toFixed(1)} MB`;

class Progress {
  /** @param {number} total */
  constructor(total, loaded = 0) {
    this.loaded = loaded;
    this.total = total;
    page.progress.max = total;
    this.show();
  }

  /** @param {number} bytes */
  add(bytes) {
    this.loaded += bytes;
    this.show();
  }

  show() {
    page.progress.value = this.loaded;
    page.bytes.textContent = `Loaded ${megabytes(this.loaded)} of ${megabytes(this.total)}`;
  }
}

/**
 * @param {string} path
 * @param {AbortSignal} [signal]
 * @returns {Promise<Response>}
 */
const request = async (path, signal) => {
  let response;
  try {
    response = await fetch(path, { signal });
  } catch (error) {
    throw gameError('missing-file', `${path}: ${asGameError(error).message}`);
  }
  if (!response.ok) {
    throw gameError('missing-file', `${path}: HTTP ${response.status}`);
  }
  return response;
};

/**
 * @param {string} path
 * @param {DownloadProgress} progress
 * @param {AbortSignal} [signal]
 * @returns {Promise<ArrayBuffer>}
 */
const download = async (path, progress, signal) => {
  const response = await request(path, signal);
  if (!response.body) {
    const bytes = await response.arrayBuffer();
    progress.add(bytes.byteLength);
    return bytes;
  }
  /** @type {TransformStream<Uint8Array, Uint8Array>} */
  const counter = new TransformStream({
    transform(part, controller) {
      progress.add(part.length);
      controller.enqueue(part);
    },
  });
  return new Response(response.body.pipeThrough(counter)).arrayBuffer();
};

/**
 * @param {string} path
 * @param {Progress} progress
 */
const downloadText = async (path, progress) =>
  new TextDecoder().decode(await download(path, progress));

/**
 * @param {Map<string, number>} sizes
 * @param {Progress} progress
 */
const runScripts = (sizes, progress) =>
  Promise.all(
    SCRIPT_FILES.map(
      (path) =>
        new Promise((resolve, reject) => {
          const script = document.createElement('script');
          script.src = path;
          // A script element that the page adds runs at once, unless async is false.
          script.async = false;
          // A script that throws as it runs still gets the load event, so only the error event
          // of the window gives its exception.
          /** @type {string | null} */
          let thrown = null;
          /** @param {ErrorEvent} event */
          const keepThrown = (event) => {
            if (event.filename === script.src) {
              thrown = event.message;
            }
          };
          window.addEventListener('error', keepThrown);
          script.addEventListener('load', () => {
            window.removeEventListener('error', keepThrown);
            if (thrown === null) {
              progress.add(sizes.get(path) ?? 0);
              resolve(undefined);
            } else {
              reject(gameError('script', `${path}: ${thrown}`));
            }
          });
          script.addEventListener('error', () => {
            window.removeEventListener('error', keepThrown);
            reject(gameError('missing-file', `${path} did not load`));
          });
          document.head.append(script);
        }),
    ),
  );

/**
 * @param {string} path
 * @param {Map<string, number>} sizes
 * @param {DownloadProgress} progress
 * @returns {Promise<WebEngine>}
 */
const importEngine = async (path, sizes, progress) => {
  try {
    /** @type {unknown} */
    const engine = await import(`./${path}`);
    if (
      typeof engine !== 'object' ||
      engine === null ||
      !('start' in engine) ||
      !('default' in engine) ||
      typeof engine.start !== 'function' ||
      typeof engine.default !== 'function'
    ) {
      throw new Error('The engine bindings have no start or init function.');
    }
    progress.add(sizes.get(path) ?? 0);
    return /** @type {WebEngine} */ (engine);
  } catch (error) {
    throw gameError('missing-file', `${path}: ${asGameError(error).message}`);
  }
};

/**
 * Only the keys of the game lose their default action, so Tab still moves the focus out of
 * the canvas.
 *
 * @param {GameHandle} game
 */
const keepGameKeys = (game) => {
  const keys = new Set(game.capturedKeys());
  page.canvas.addEventListener('keydown', (event) => {
    if (keys.has(event.code)) {
      event.preventDefault();
    }
  });
};

/**
 * @param {unknown} value
 * @returns {value is ListedFile}
 */
const isListedFile = (value) =>
  typeof value === 'object' &&
  value !== null &&
  'path' in value &&
  typeof value.path === 'string' &&
  'size' in value &&
  typeof value.size === 'number' &&
  (!('kind' in value) ||
    value.kind === 'scene' ||
    value.kind === 'prefab' ||
    value.kind === 'font');

const listedFiles = async () => {
  const response = await request('files.json');
  // A host can send an HTML page for a missing file, and that is not a list of files either.
  /** @type {unknown} */
  const list = await response.json().catch(() => null);
  const files = typeof list === 'object' && list !== null && 'files' in list ? list.files : null;
  if (!Array.isArray(files) || !files.every(isListedFile)) {
    throw gameError('missing-file', 'files.json does not list the files of the game');
  }
  return files;
};

/**
 * @param {Level} level
 * @returns {EngineFiles}
 */
const engineFiles = (level) => {
  const folder = level === 'standard' ? '' : `${level}/`;
  return { bindings: folder + ENGINE_BINDINGS, wasm: folder + ENGINE_FILE };
};

/**
 * @param {EngineFiles} files
 * @param {Map<string, number>} sizes
 * @param {Progress} progress
 * @returns {Promise<{ engine: WebEngine } | { error: GameError }>}
 */
const loadEngine = async (files, sizes, progress) => {
  const controller = new AbortController();
  const { signal } = controller;
  // A dynamic import can finish after the next attempt starts.
  /** @type {DownloadProgress} */
  const engineProgress = {
    add(bytes) {
      if (!signal.aborted) progress.add(bytes);
    },
  };
  try {
    const [engine, wasm] = await Promise.all([
      importEngine(files.bindings, sizes, engineProgress),
      download(files.wasm, engineProgress, signal),
    ]);
    await engine.default({ module_or_path: wasm });
    const log = params.get('log');
    if (log !== null) engine.setLogLevel(log);
    return { engine };
  } catch (error) {
    controller.abort();
    return { error: asGameError(error) };
  }
};

/**
 * @param {string[]} paths
 * @param {Progress} progress
 * @returns {Promise<Record<string, string>>}
 */
const downloadProjectText = async (paths, progress) => {
  const entries = await Promise.all(
    paths.map(async (path) => {
      const text = await downloadText(path, progress);
      return /** @type {[string, string]} */ ([path.slice(GAME_FOLDER.length), text]);
    }),
  );
  return Object.fromEntries(entries);
};

/**
 * @param {string[]} paths
 * @param {Progress} progress
 * @returns {Promise<Record<string, Uint8Array>>}
 */
const downloadProjectBytes = async (paths, progress) => {
  const entries = await Promise.all(
    paths.map(async (path) => {
      const bytes = new Uint8Array(await download(path, progress));
      return /** @type {[string, Uint8Array]} */ ([path.slice(GAME_FOLDER.length), bytes]);
    }),
  );
  return Object.fromEntries(entries);
};

/**
 * @param {string} manifestPath
 * @param {Record<'scene' | 'prefab' | 'font', string[]>} paths
 * @param {Map<string, number>} sizes
 * @param {Progress} progress
 * @returns {Promise<GameFiles>}
 */
const loadGameFiles = async (manifestPath, paths, sizes, progress) => {
  const [manifest, scenes, prefabs, fonts] = await Promise.all([
    downloadText(manifestPath, progress),
    downloadProjectText(paths.scene, progress),
    downloadProjectText(paths.prefab, progress),
    downloadProjectBytes(paths.font, progress),
    runScripts(sizes, progress),
  ]);
  const assets = [...sizes.keys()]
    .filter(
      (path) =>
        path.startsWith(`${GAME_FOLDER}assets/`) || path.startsWith(`${GAME_FOLDER}composed/`),
    )
    .map((path) => path.slice(GAME_FOLDER.length));
  return { manifest, scenes, prefabs, fonts, assets };
};

const replaceCanvas = () => {
  // A canvas that had a WebGPU or WebGL2 context cannot open another kind of context.
  const canvas = /** @type {HTMLCanvasElement} */ (page.canvas.cloneNode(false));
  page.canvas.replaceWith(canvas);
  page.canvas = canvas;
};

const loadAndStart = async () => {
  const listed = await listedFiles();
  const sizes = new Map(listed.map(({ path, size }) => [path, size]));
  /** @param {ListedFile['kind']} kind */
  const pathsOf = (kind) => listed.filter((file) => file.kind === kind).map(({ path }) => path);
  const paths = { scene: pathsOf('scene'), prefab: pathsOf('prefab'), font: pathsOf('font') };
  const manifestPath = `${GAME_FOLDER}phi.toml`;
  const sharedSize = [
    manifestPath,
    ...SCRIPT_FILES,
    ...paths.scene,
    ...paths.prefab,
    ...paths.font,
  ].reduce((total, path) => total + (sizes.get(path) ?? 0), 0);
  const levels = browserRenderLevels(params, projectLevel, page.webGpu.checked);
  /** @type {GameFiles | undefined} */
  let shared;
  let lastError = gameError('no-graphics', 'No renderer could start.');
  for await (const level of levels) {
    const files = engineFiles(level);
    const engineSize = (sizes.get(files.bindings) ?? 0) + (sizes.get(files.wasm) ?? 0);
    const progress = new Progress(sharedSize + engineSize, shared ? sharedSize : 0);
    const engineLoad = loadEngine(files, sizes, progress);
    shared ??= await loadGameFiles(manifestPath, paths, sizes, progress);
    const loaded = await engineLoad;
    if ('error' in loaded) {
      lastError = loaded.error;
    } else {
      // The canvas must have its size before the start.
      page.canvas.hidden = false;
      try {
        const game = await loaded.engine.start(page.canvas, shared, { onError: showError });
        keepGameKeys(game);
        page.loading.hidden = true;
        page.canvas.focus();
        return;
      } catch (error) {
        lastError = asGameError(error);
        if (lastError.kind !== 'no-graphics') throw lastError;
        replaceCanvas();
      }
    }
    console.warn(`The ${level} renderer could not start. ${lastError.message}`);
  }
  throw lastError;
};

const play = () => {
  page.start.hidden = true;
  page.loading.hidden = false;
  // The start panel is now hidden, so the progress takes the focus.
  page.progress.focus();
  loadAndStart().catch((error) => showError(asGameError(error)));
};

const canSetWebGpu =
  isDesktopLinux(navigator.userAgent) && renderLevelCap(projectLevel, params.get('level')) === null;
if (canSetWebGpu) {
  try {
    page.webGpu.checked = localStorage.getItem(WEBGPU_SETTING) === 'true';
  } catch (error) {
    console.warn('The WebGPU setting could not be read.', error);
  }
  page.webGpu.addEventListener('change', () => {
    try {
      localStorage.setItem(WEBGPU_SETTING, String(page.webGpu.checked));
    } catch (error) {
      console.warn('The WebGPU setting could not be saved.', error);
    }
  });
}

page.reload.addEventListener('click', () => window.location.reload());
if (!window.matchMedia('(any-pointer: fine)').matches) {
  page.controls.hidden = true;
  page.noPointer.hidden = false;
} else if (params.has('play')) {
  // ?play tells the loader that the player already selected Play on the page around the frame.
  play();
} else {
  page.play.hidden = false;
  page.webGpuSetting.hidden = !canSetWebGpu;
  page.play.addEventListener('click', play, { once: true });
}
