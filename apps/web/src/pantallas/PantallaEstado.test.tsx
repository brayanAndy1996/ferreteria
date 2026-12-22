import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { PantallaEstado } from './PantallaEstado';

// Se simula la red, no el cliente: así también se prueba cómo lee las respuestas.
const red = vi.fn<(ruta: string) => Promise<Response>>();

const json = (status: number, cuerpo: unknown) => () =>
  Promise.resolve(
    new Response(JSON.stringify(cuerpo), { status, headers: { 'Content-Type': 'application/json' } }),
  );
const enLinea = json(200, { estado: 'en_linea', version: '0.1.0' });
const sinBase = json(503, { estado: 'sin_base', version: '0.1.0' });
const redCaida = () => Promise.reject(new TypeError('Failed to fetch'));
const paginaDeError = () =>
  Promise.resolve(
    new Response('<!doctype html><html><body><h1>502 Bad Gateway</h1></body></html>', {
      status: 502,
      headers: { 'Content-Type': 'text/html' },
    }),
  );

function abrir(respuesta: () => Promise<Response>) {
  red.mockImplementation(respuesta);
  vi.stubGlobal('fetch', red);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <PantallaEstado />
    </QueryClientProvider>,
  );
}

/** Espera a que el aviso de estado muestre el título. */
const aviso = (titulo: string) => within(screen.getByRole('status')).findByText(titulo);

/** Valor que acompaña a «Versión del servidor». */
const version = () => screen.getByRole('definition').textContent;

describe('Pantalla de estado', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    red.mockReset();
  });

  it('con 200 dice «Servidor en línea» y muestra la versión', async () => {
    abrir(enLinea);

    await aviso('Servidor en línea');
    expect(version()).toBe('0.1.0');
    expect(red.mock.calls[0]?.[0]).toBe('/v1/salud');
  });

  it('con 503 dice que no hay base de datos y conserva la versión', async () => {
    abrir(sinBase);

    await aviso('Servidor sin base de datos');
    expect(version()).toBe('0.1.0');
    expect(screen.queryByText('Servidor en línea')).toBeNull();
  });

  it.each([
    ['la red caída', redCaida],
    ['una respuesta que no es JSON', paginaDeError],
  ])('con %s dice que no hay conexión, sin versión ni detalles técnicos', async (_caso, respuesta) => {
    abrir(respuesta);

    await aviso('Sin conexión con el servidor');
    expect(version()).toBe('No disponible');
    expect(document.body.textContent).not.toMatch(/Failed to fetch|Bad Gateway|SyntaxError|JSON|502/);
    expect(screen.getByRole('button', { name: 'Volver a comprobar' }).hasAttribute('disabled')).toBe(false);
  });

  it('«Volver a comprobar» pasa de caído a en línea', async () => {
    abrir(redCaida);
    await aviso('Sin conexión con el servidor');

    red.mockImplementation(enLinea);
    fireEvent.click(screen.getByRole('button', { name: 'Volver a comprobar' }));

    // La espera por defecto (1 s) es menor que el refresco automático (10 s): lo logra el botón.
    await aviso('Servidor en línea');
    expect(version()).toBe('0.1.0');
  });
});
