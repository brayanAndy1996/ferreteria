import js from '@eslint/js';
import reactHooks from 'eslint-plugin-react-hooks';
import globals from 'globals';
import tseslint from 'typescript-eslint';

const usar =
  'Llama al servidor con el cliente generado (src/api/generado); solo src/api/cliente.ts habla con la red.';

export default tseslint.config(
  { ignores: ['dist', 'src/api/.comprobacion'] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  reactHooks.configs.flat.recommended,
  {
    files: ['**/*.{ts,tsx}'],
    languageOptions: { globals: globals.browser },
  },
  {
    files: ['**/*.{js,mjs}', '*.config.ts'],
    languageOptions: { globals: globals.node },
  },
  {
    files: ['**/*.{ts,tsx,js,mjs}'],
    rules: {
      '@typescript-eslint/no-explicit-any': 'error',
      'no-restricted-globals': [
        'error',
        { name: 'fetch', message: usar },
        { name: 'XMLHttpRequest', message: usar },
      ],
      'no-restricted-properties': [
        'error',
        ...['window', 'globalThis', 'self'].flatMap((object) =>
          ['fetch', 'XMLHttpRequest'].map((property) => ({ object, property, message: usar })),
        ),
      ],
      'no-restricted-imports': [
        'error',
        { paths: [{ name: 'axios', message: usar }], patterns: [{ group: ['axios/*'], message: usar }] },
      ],
      'no-restricted-syntax': [
        'error',
        { selector: 'ImportExpression[source.value=/^axios/]', message: usar },
      ],
    },
  },
  {
    files: ['src/api/cliente.ts'],
    rules: { 'no-restricted-globals': 'off' },
  },
);
