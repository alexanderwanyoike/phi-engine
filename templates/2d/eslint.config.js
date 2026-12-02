import { configs, plugins, rules } from 'eslint-config-airbnb-extended';
import prettier from 'eslint-config-prettier';
import tseslint from 'typescript-eslint';

const typescriptFiles = ['scripts/**/*.ts'];

const [restrictedSyntaxLevel, ...restrictedSyntax] = rules.base.style.rules['no-restricted-syntax'];

export default [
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
      // Phi runs scripts as ES2022, so nothing adds it.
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
      // Scenes and registerComponents() find a component by its class name, so components use
      // named exports.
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
  prettier,
];
