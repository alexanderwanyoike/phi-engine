import { configs, plugins, rules } from 'eslint-config-airbnb-extended';
import prettier from 'eslint-config-prettier';
import tseslint from 'typescript-eslint';

const typescriptFiles = [
  'sdk/**/*.ts',
  'examples/*/scripts/**/*.ts',
  'tests/web/*.ts',
  'tests/replay/*/scripts/**/*.ts',
  'tests/web/mouse-look-project/scripts/**/*.ts',
  'tests/web/fixtures/meshy/scripts/**/*.ts',
  'tests/web/fixtures/animation/scripts/**/*.ts',
  'tests/web/fixtures/portal/scripts/**/*.ts',
  'tests/web/fixtures/shaders/scripts/**/*.ts',
  'tests/web/fixtures/layers/scripts/**/*.ts',
  'tests/web/fixtures/markers/scripts/**/*.ts',
  'tests/sdk-types/**/*.ts',
  // The loader page has JSDoc types, and its tsconfig.json checks them.
  'crates/phi_cli/web/*.{js,d.ts}',
];

const [underscoreLevel, underscoreOptions] = rules.base.style.rules['no-underscore-dangle'];
const [restrictedSyntaxLevel, ...restrictedSyntax] = rules.base.style.rules['no-restricted-syntax'];

export default [
  // The site and each template have their own config. The crate test fixtures are not part of
  // the SDK or the examples. The loader page of the web build is the only script in crates/.
  {
    ignores: [
      'site/',
      'templates/',
      'crates/*',
      '!crates/phi_cli/',
      'crates/phi_cli/*',
      '!crates/phi_cli/web/',
      'target/',
      'tests/web/page/build/',
      'tests/web/page/jump-buffer/',
      'tests/web/page/mouse-look/',
      'tests/web/page/template-2d/',
      'tests/web/page/meshy-build/',
      'tests/web/page/animation-build/',
      'tests/web/page/portal-build/',
      'tests/web/page/shader-build/',
      'tests/web/fixtures/animation/phi-names.d.ts',
      'tests/web/fixtures/portal/phi-names.d.ts',
      'tests/web/fixtures/shaders/phi-names.d.ts',
      'tests/web/page/layers-build/',
      'tests/web/fixtures/layers/phi-names.d.ts',
      'tests/web/page/markers-build/',
      'tests/web/fixtures/markers/phi-names.d.ts',
      'tests/web/fixtures/meshy/phi-names.d.ts',
      'tests/web/page/hooks/',
    ],
  },
  plugins.stylistic,
  plugins.importX,
  ...configs.base.recommended,
  plugins.typescriptEslint,
  ...configs.base.typescript,
  ...tseslint.configs.recommendedTypeChecked.map((config) => ({
    ...config,
    files: typescriptFiles,
  })),
  {
    files: typescriptFiles,
    languageOptions: {
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
    rules: {
      '@typescript-eslint/no-explicit-any': 'error',
      // Airbnb bans for...of because a build for old browsers adds regenerator-runtime for it.
      // The scripts run as ES2022, so nothing adds it, and the runtime loops need for...of to
      // see the components that a hook adds during the loop.
      'no-restricted-syntax': [
        restrictedSyntaxLevel,
        ...restrictedSyntax.filter(({ selector }) => selector !== 'ForOfStatement'),
      ],
      // Each name comes from its module, such as phi-engine/scene. The package root exports
      // nothing, and a relative path to the SDK folder skips the exports map of the package.
      'no-restricted-imports': [
        'error',
        {
          paths: [
            { name: 'phi-engine', message: 'Import from a module, such as phi-engine/scene.' },
          ],
          patterns: [
            {
              regex: '^\\.{1,2}/(.*/)?sdk(/|$)',
              message: 'Import the SDK by its package name, such as phi-engine/scene.',
            },
          ],
        },
      ],
      // The Rust host reads these global names of the runtime.
      'no-underscore-dangle': [
        underscoreLevel,
        {
          ...underscoreOptions,
          allow: ['__phiProtocolVersion', '__phiStep', '__phiTakeSaves', '__phiPhysics'],
        },
      ],
      // Named exports keep one name for each class in each import. The scenes and
      // registerComponents() find a component by that class name.
      'import-x/prefer-default-export': 'off',
      // TypeScript knows when a switch covers each member of a union. A default branch there
      // would hide a member that a later change adds, so this rule replaces default-case.
      'default-case': 'off',
      '@typescript-eslint/switch-exhaustiveness-check': [
        'error',
        { requireDefaultForNonUnion: true },
      ],
      // noImplicitReturns in tsconfig.json checks the return paths with the types.
      'consistent-return': 'off',
    },
  },
  {
    // phi-names.d.ts of each game adds its names to this interface by module augmentation,
    // which needs an interface to add to. The SDK has no names of its own.
    files: ['sdk/game/GameNames.ts'],
    rules: {
      '@typescript-eslint/no-empty-object-type': ['error', { allowInterfaces: 'always' }],
    },
  },
  {
    // Browser and Node ESM imports need the file extension. The web build writes
    // phi_web.js next to loader.js, and phi_web.d.ts gives its types.
    files: ['crates/phi_cli/web/*.js', 'tests/web-unit/*.mjs'],
    rules: {
      'import-x/extensions': ['error', 'always'],
      'import-x/no-unresolved': ['error', { ignore: ['^\\./phi_web\\.js$'] }],
    },
  },
  {
    // A recovered startup failure belongs in the console, not in the player's error panel.
    files: ['crates/phi_cli/web/loader.js'],
    rules: { 'no-console': ['error', { allow: ['warn'] }] },
  },
  {
    // Node runs the frame measurement with its type stripping, which needs the extension of
    // each relative import.
    files: ['tests/web/measureFrameWork.ts'],
    rules: {
      'import-x/extensions': ['error', 'always', { ignorePackages: true }],
    },
  },
  prettier,
];
