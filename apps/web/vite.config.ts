import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [react()],
  server: {
    port: 5173,
    // Si el puerto está ocupado es mejor fallar que abrir en otro sin avisar.
    strictPort: true,
    proxy: { '/v1': 'http://localhost:3000' },
  },
  test: {
    environment: 'jsdom',
    // Con globales, testing-library desmonta solo entre pruebas.
    globals: true,
  },
});
