// Límites de cada rol. Lo ejecuta Claude Code antes de cada herramienta.
// Salida 2 = bloqueado. Es una barrera contra descuidos, no una caja de seguridad:
// un comando de consola rebuscado podría esquivarla (ver docs/04-metodologia.md).
import { pathToFileURL } from 'node:url';

const PRUEBAS = [
  /(^|\/)tests?\//, /(^|\/)integration_test\//, /(^|\/)e2e\//,
  /\.(test|spec)\.[cm]?[jt]sx?$/, /_test\.dart$/, /\.snap$/, /\.proptest-regressions$/,
];
const OCULTOS = /(^|[\s"'=:/\\])holdout([/\\\s"']|$)/;
const GENERADO = [/^apps\/api\/openapi\.json$/, /^apps\/web\/src\/api\/generado\//];

// escribe: rutas permitidas · pruebas: si puede escribir pruebas
const ROLES = {
  backend: { escribe: [/^apps\/api\//, /^crates\//, /^migraciones\//, /^\.sqlx\//, /^Cargo\.(toml|lock)$/, /^clippy\.toml$/, /^rust-toolchain\.toml$/], implementa: true },
  frontend: { escribe: [/^apps\/web\//], implementa: true },
  movil: { escribe: [/^apps\/movil_caja\//, /^Cargo\.lock$/], implementa: true },
  devops: { escribe: [/^despliegue\//, /^reglas\//, /^\.github\//, /^docs\/specs\//, /^\.(gitignore|gitattributes|dockerignore|editorconfig|semgrepignore)$/, /^\.gitleaks\.toml$/, /^README\.md$/], implementa: true },
  tester: { escribe: [/^docs\/specs\//], pruebas: true },
  adversario: { escribe: [/^docs\/specs\/HALLAZGOS\.md$/], pruebas: true },
  arquitecto: { escribe: [/^docs\//, /^\.claude\//, /^CLAUDE\.md$/, /^crates\/contratos\//] },
};

const ESCRITURA = new Set(['Edit', 'Write', 'MultiEdit', 'NotebookEdit']);
const COMANDO_ESCRIBE = /(>>?|\btee\b|\bsed\b[^|;&]*\s-i|\bperl\b[^|;&]*\s-i|\brm\b|\bmv\b|\bcp\b|\btruncate\b|\bgit\s+(checkout|restore|apply|rm|mv)\b|Set-Content|Out-File|Remove-Item)/;
const es = (lista, ruta) => lista.some((r) => r.test(ruta));

export function relativa(ruta, raiz) {
  const n = (s) => s.replace(/\\/g, '/').replace(/\/+$/, '');
  const [r, b] = [n(ruta), n(raiz)];
  const partes = [];
  const absoluta = /^([a-z]:)?\//i.test(r);
  const dentro = !absoluta ? r : r.toLowerCase().startsWith(b.toLowerCase() + '/') ? r.slice(b.length + 1) : null;
  if (dentro === null) return null;
  for (const p of dentro.split('/')) {
    if (p === '..') { if (!partes.length) return null; partes.pop(); } else if (p && p !== '.') partes.push(p);
  }
  return partes.join('/');
}

/** Devuelve el motivo del bloqueo, o null si se permite. */
export function revisar({ agent_type: rol, tool_name: herramienta, tool_input: entrada = {} }, raiz) {
  const limite = ROLES[rol];
  if (!limite) return null;
  const ruta = entrada.file_path ?? entrada.notebook_path ?? entrada.path;

  if (limite.implementa) {
    const texto = [ruta, entrada.pattern, entrada.glob, entrada.command].filter(Boolean).join(' ');
    if (OCULTOS.test(` ${texto} `)) return `${rol} no puede leer ni tocar escenarios ocultos (holdout).`;
  }
  if (ESCRITURA.has(herramienta)) {
    const r = relativa(ruta ?? '', raiz);
    if (r === null) return null; // fuera del repositorio: carpeta temporal
    if (es(PRUEBAS, r)) return limite.pruebas ? null : `${rol} no edita pruebas (${r}). Si una parece mal, repórtalo.`;
    if (es(GENERADO, r)) return `${r} se genera: corre el generador, no lo edites a mano.`;
    if (!es(limite.escribe, r)) return `${rol} no escribe en ${r}. Repórtalo al orquestador.`;
  }
  if (herramienta === 'Bash' && !limite.pruebas && COMANDO_ESCRIBE.test(entrada.command ?? '')) {
    const toca = (entrada.command.match(/[^\s"'`;|&<>()]+/g) ?? [])
      .map((p) => relativa(p, raiz)).filter(Boolean).find((p) => es(PRUEBAS, p));
    if (toca) return `${rol} no modifica pruebas desde la consola (${toca}).`;
  }
  return null;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  let texto = '';
  for await (const parte of process.stdin) texto += parte;
  try {
    const datos = JSON.parse(texto);
    const motivo = revisar(datos, process.env.CLAUDE_PROJECT_DIR ?? datos.cwd ?? process.cwd());
    if (motivo) { console.error(motivo); process.exit(2); }
  } catch (e) {
    console.error(`No se pudo revisar el límite del rol: ${e.message}`);
    process.exit(2);
  }
}
