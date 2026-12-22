// Genera el cliente en una carpeta aparte y la compara con la del repositorio, sin tocarla.
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const raiz = fileURLToPath(new URL('..', import.meta.url));
const actual = path.join(raiz, 'src/api/generado');
const temporal = path.join(raiz, 'src/api/.comprobacion');

// Se ejecuta con node porque en Windows el acceso directo de npm es un .cmd.
const requerir = createRequire(import.meta.url);
const paquete = requerir.resolve('orval/package.json');
const orval = path.join(path.dirname(paquete), requerir(paquete).bin.orval);

function leer(carpeta) {
  const archivos = new Map();
  if (!existsSync(carpeta)) return archivos;
  for (const nombre of readdirSync(carpeta, { recursive: true })) {
    const ruta = path.join(carpeta, nombre);
    if (statSync(ruta).isFile()) {
      archivos.set(nombre, readFileSync(ruta, 'utf8').replaceAll('\r\n', '\n'));
    }
  }
  return archivos;
}

let distintos;
try {
  rmSync(temporal, { recursive: true, force: true });
  execFileSync(process.execPath, [orval], {
    cwd: raiz,
    env: { ...process.env, ORVAL_SALIDA: './src/api/.comprobacion' },
    stdio: 'inherit',
  });
  const nuevos = leer(temporal);
  const viejos = leer(actual);
  if (nuevos.size === 0) throw new Error('orval no generó ningún archivo.');
  distintos = [...new Set([...nuevos.keys(), ...viejos.keys()])].filter(
    (nombre) => nuevos.get(nombre) !== viejos.get(nombre),
  );
} finally {
  rmSync(temporal, { recursive: true, force: true });
}

if (distintos.length > 0) {
  console.error(`El cliente no está al día: ${distintos.join(', ')}. Corre «npm run generar».`);
  process.exit(1);
}
console.log('El cliente está al día.');
