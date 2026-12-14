import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const tools =
  process.env['RICEMATH_JS_TOOLS'] ?? join(homedir(), '.local/share/ricemath-js-tools');
const require = createRequire(join(tools, 'package.json'));
const tseslint = require('typescript-eslint');
const here = dirname(fileURLToPath(import.meta.url));

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ['src/**/*.ts', 'tests/**/*.ts'],
    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject: ['tests/*.ts'],
          maximumDefaultProjectFileMatchLimit: 6,
        },
        tsconfigRootDir: here,
      },
    },
    rules: {
      'no-warning-comments': 'error',
      '@typescript-eslint/explicit-function-return-type': 'error',
      'max-lines-per-function': ['error', 80],
      complexity: ['error', 20],
    },
  },
);
