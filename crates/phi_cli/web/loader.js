/** @typedef {import('./phi_web.js').ErrorKind} ErrorKind */
/** @typedef {import('./phi_web.js').GameError} GameError */
/** @typedef {import('./phi_web.js').GameHandle} GameHandle */
/** @typedef {{ path: string, size: number }} ListedFile */

/** The folder of the project files in the build. */
const GAME_FOLDER = 'game/';
const ENGINE_BINDINGS = 'phi_web.js';
const ENGINE_FILE = 'phi_web_bg.wasm';
/** The page runs these in order, before the start, because the policy forbids eval. */
const SCRIPT_FILES = [`${GAME_FOLDER}shim.js`, `${GAME_FOLDER}scripts.js`];

/** @type {Record<ErrorKind, { title: string, help: string }>} */
const ERROR_TEXT = {
  'missing-file': {
    title: 'A game file is missing',
    help: 'The game cannot load this file. Reload the page. If the error stays, tell the developer of the game.',
  },
  'no-graphics': {
    title: 'This browser cannot show the game',
    help: 'The game needs WebGL2 graphics. Turn on graphics acceleration in the browser settings, or use a different browser.',
  },
  script: {
    title: 'A game script stopped with an error',
    help: 'Reload the page to start the game again. If the error stays, tell the developer of the game.',
  },
  engine: {
    title: 'The engine stopped with an error',
    help: 'Reload the page to start the game again. If the error stays, tell the developer of the game.',
  },
};

/**
 * The element of index.html with this id.
 *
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

/**
 * An error with a kind, as the engine gives.
 *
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

/** Shows the bytes that the page has loaded, of all the bytes from files.json. */
class Progress {
  /** @param {number} total */
  constructor(total) {
    this.loaded = 0;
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
 * The response for a file of the build, or a missing-file error.
 *
 * @param {string} path
 * @returns {Promise<Response>}
 */
const request = async (path) => {
  let response;
  try {
    response = await fetch(path);
  } catch (error) {
    throw gameError('missing-file', `${path}: ${asGameError(error).message}`);
  }
  if (!response.ok) {
    throw gameError('missing-file', `${path}: HTTP ${response.status}`);
  }
  return response;
};

/**
 * The bytes of a file. The progress grows with each part of the download.
 *
 * @param {string} path
 * @param {Progress} progress
 * @returns {Promise<ArrayBuffer>}
 */
const download = async (path, progress) => {
  const response = await request(path);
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
 * Runs the script files in order with script elements.
 *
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
 * @param {Map<string, number>} sizes
 * @param {Progress} progress
 */
const importEngine = async (sizes, progress) => {
  try {
    const engine = await import('./phi_web.js');
    progress.add(sizes.get(ENGINE_BINDINGS) ?? 0);
    return engine;
  } catch (error) {
    throw gameError('missing-file', `${ENGINE_BINDINGS}: ${asGameError(error).message}`);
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
  typeof value.size === 'number';

/** The path and size of each file of the build, from files.json. */
const listedFiles = async () => {
  /** @type {unknown} */
  const list = await (await request('files.json')).json();
  const files = typeof list === 'object' && list !== null && 'files' in list ? list.files : null;
  if (!Array.isArray(files) || !files.every(isListedFile)) {
    throw gameError('missing-file', 'files.json does not list the files of the game');
  }
  return files;
};

const loadAndStart = async () => {
  const sizes = new Map((await listedFiles()).map(({ path, size }) => [path, size]));
  const scenePaths = [...sizes.keys()].filter(
    (path) => path.startsWith(GAME_FOLDER) && path.endsWith('.scene.json'),
  );
  const manifestPath = `${GAME_FOLDER}phi.toml`;
  const loaded = [ENGINE_BINDINGS, ENGINE_FILE, manifestPath, ...SCRIPT_FILES, ...scenePaths];
  const progress = new Progress(loaded.reduce((total, path) => total + (sizes.get(path) ?? 0), 0));

  const [engine, engineFile, manifest, sceneTexts] = await Promise.all([
    importEngine(sizes, progress),
    download(ENGINE_FILE, progress),
    downloadText(manifestPath, progress),
    Promise.all(scenePaths.map((path) => downloadText(path, progress))),
    runScripts(sizes, progress),
  ]);
  await engine.default({ module_or_path: engineFile });
  const scenes = Object.fromEntries(
    scenePaths.map((path, index) => [path.slice(GAME_FOLDER.length), sceneTexts[index]]),
  );
  // The canvas must have its size before the start, so it shows under the progress.
  page.canvas.hidden = false;
  const game = await engine.start(page.canvas, { manifest, scenes }, { onError: showError });
  keepGameKeys(game);
  page.loading.hidden = true;
  page.canvas.focus();
};

const play = () => {
  page.start.hidden = true;
  page.loading.hidden = false;
  // The focused Play button is now hidden, so the focus goes to the progress.
  page.progress.focus();
  loadAndStart().catch((error) => showError(asGameError(error)));
};

const browserHasWebgl2 = () => {
  const context = document.createElement('canvas').getContext('webgl2');
  context?.getExtension('WEBGL_lose_context')?.loseContext();
  return context !== null;
};

page.reload.addEventListener('click', () => window.location.reload());
if (!window.matchMedia('(any-pointer: fine)').matches) {
  page.controls.hidden = true;
  page.noPointer.hidden = false;
} else if (!browserHasWebgl2()) {
  showError(gameError('no-graphics', 'The browser gave no WebGL2 context.'));
} else {
  page.play.hidden = false;
  page.play.addEventListener('click', play, { once: true });
}
