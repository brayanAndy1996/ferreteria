import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { revisar, relativa } from './limites.mjs';

const RAIZ = '/repo';
const pide = (rol, herramienta, entrada, raiz = RAIZ) =>
  revisar({ agent_type: rol, tool_name: herramienta, tool_input: entrada }, raiz);
const edita = (rol, ruta) => pide(rol, 'Edit', { file_path: `${RAIZ}/${ruta}` });

test('quien implementa no edita pruebas', () => {
  for (const [rol, ruta] of [
    ['backend', 'apps/api/tests/salud.rs'], ['backend', 'crates/dominio/tests/dinero.rs'],
    ['frontend', 'apps/web/src/App.test.tsx'], ['frontend', 'apps/web/e2e/venta.ts'],
    ['movil', 'apps/movil_caja/test/inicio_test.dart'], ['devops', 'reglas/tests/dinero.rs'],
  ]) assert.match(edita(rol, ruta) ?? '', /no edita pruebas/, `${rol} ${ruta}`);
});

test('quien implementa escribe en lo suyo y lee las pruebas visibles', () => {
  assert.equal(edita('backend', 'apps/api/src/main.rs'), null);
  assert.equal(edita('frontend', 'apps/web/src/App.tsx'), null);
  assert.equal(edita('movil', 'apps/movil_caja/lib/main.dart'), null);
  assert.equal(edita('devops', '.github/workflows/ci.yml'), null);
  assert.equal(pide('backend', 'Read', { file_path: '/repo/apps/api/tests/salud.rs' }), null);
});

test('nadie escribe en la carpeta de otro', () => {
  for (const [rol, ruta] of [
    ['backend', 'apps/web/src/App.tsx'], ['frontend', 'apps/api/src/main.rs'], ['movil', 'crates/nucleo_app/src/lib.rs'],
    ['tester', 'apps/api/src/main.rs'], ['adversario', 'crates/dominio/src/lib.rs'], ['arquitecto', 'apps/api/src/main.rs'],
    ['devops', 'apps/api/src/main.rs'], ['backend', '.claude/settings.json'], ['backend', 'docs/02-requerimientos.md'],
  ]) assert.match(edita(rol, ruta) ?? '', /no escribe en/, `${rol} ${ruta}`);
});

test('tester y adversario escriben pruebas', () => {
  assert.equal(edita('tester', 'apps/api/tests/salud.rs'), null);
  assert.equal(edita('adversario', 'crates/dominio/tests/ataques.rs'), null);
});

test('los escenarios ocultos no se leen por ninguna vía', () => {
  const r = 'docs/specs/002-acceso/holdout';
  assert.match(pide('backend', 'Read', { file_path: `/repo/${r}/uno.rs` }), /ocultos/);
  assert.match(pide('frontend', 'Grep', { pattern: 'x', path: `/repo/${r}` }), /ocultos/);
  assert.match(pide('movil', 'Glob', { pattern: 'docs/**/holdout/*' }), /ocultos/);
  assert.match(pide('backend', 'Bash', { command: 'git show origin/holdout/002-acceso:x' }), /ocultos/);
  assert.equal(pide('tester', 'Read', { file_path: `/repo/${r}/uno.rs` }), null);
});

test('la consola tampoco modifica pruebas', () => {
  for (const command of ['echo x > apps/api/tests/salud.rs', "sed -i 's/a/b/' crates/dominio/tests/d.rs", 'rm -rf apps/api/tests/salud.rs', 'git checkout HEAD~1 -- apps/api/tests/salud.rs'])
    assert.match(pide('backend', 'Bash', { command }) ?? '', /desde la consola/, command);
  assert.equal(pide('backend', 'Bash', { command: 'cargo nextest run -p api > /tmp/salida.txt' }), null);
});

test('lo generado no se edita a mano', () => {
  assert.match(edita('backend', 'apps/api/openapi.json'), /se genera/);
  assert.match(edita('frontend', 'apps/web/src/api/generado/api.ts'), /se genera/);
});

test('rutas de Windows, con .. y fuera del repositorio', () => {
  const raiz = 'C:\\proyectos\\ferreteria';
  assert.match(pide('backend', 'Write', { file_path: 'C:\\proyectos\\ferreteria\\apps\\api\\tests\\a.rs' }, raiz), /no edita pruebas/);
  assert.match(edita('backend', 'apps/api/src/../tests/a.rs'), /no edita pruebas/);
  assert.equal(relativa('/repo/a/../../otro', RAIZ), null);
  assert.equal(pide('backend', 'Write', { file_path: '/tmp/nota.txt' }), null);
});

test('la conversación principal no tiene límites', () => {
  assert.equal(pide(undefined, 'Edit', { file_path: '/repo/apps/api/tests/a.rs' }), null);
});

test('el programa bloquea con salida 2 y explica por qué', () => {
  const corre = (input) => spawnSync(process.execPath, [fileURLToPath(new URL('./limites.mjs', import.meta.url))],
    { input, encoding: 'utf8', env: { ...process.env, CLAUDE_PROJECT_DIR: RAIZ } });
  const malo = corre(JSON.stringify({ agent_type: 'backend', tool_name: 'Edit', tool_input: { file_path: '/repo/apps/api/tests/a.rs' } }));
  assert.equal(malo.status, 2);
  assert.match(malo.stderr, /no edita pruebas/);
  assert.equal(corre(JSON.stringify({ agent_type: 'backend', tool_name: 'Edit', tool_input: { file_path: '/repo/apps/api/src/a.rs' } })).status, 0);
  assert.equal(corre('esto no es json').status, 2);
});
