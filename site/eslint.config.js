import { configs, plugins } from 'eslint-config-airbnb-extended';
import prettier from 'eslint-config-prettier';
import tseslint from 'typescript-eslint';

const typescriptFiles = ['.vitepress/**/*.ts'];

export default [
  { ignores: ['node_modules/', 'reference/', '.vitepress/cache/', '.vitepress/dist/'] },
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
    },
  },
  {
    rules: {
      // The site has no runtime bundle of its own. All packages are build-time tools.
      'import-x/no-extraneous-dependencies': ['error', { devDependencies: true }],
    },
  },
  prettier,
];
