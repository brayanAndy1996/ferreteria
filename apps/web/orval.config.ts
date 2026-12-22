import { defineConfig } from 'orval';

// La comprobación genera en otra carpeta, al mismo nivel para que las rutas relativas coincidan.
const salida = process.env['ORVAL_SALIDA'] ?? './src/api/generado';

export default defineConfig({
  ferreteria: {
    input: '../api/openapi.json',
    output: {
      target: `${salida}/ferreteria.ts`,
      mode: 'split',
      client: 'react-query',
      httpClient: 'fetch',
      clean: true,
      override: {
        mutator: { path: './src/api/cliente.ts', name: 'cliente' },
      },
    },
  },
});
