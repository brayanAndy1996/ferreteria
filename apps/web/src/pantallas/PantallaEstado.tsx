import { useSalud } from '../api/generado/ferreteria';

const CADA_MS = 10_000;

const VISTAS = {
  comprobando: {
    titulo: 'Comprobando el servidor',
    detalle: 'Espera un momento.',
  },
  en_linea: {
    titulo: 'Servidor en línea',
    detalle: 'El servidor y su base de datos responden.',
  },
  sin_base: {
    titulo: 'Servidor sin base de datos',
    detalle: 'El servidor responde, pero no llega a sus datos. Espera un momento y vuelve a comprobar.',
  },
  sin_conexion: {
    titulo: 'Sin conexión con el servidor',
    detalle: 'Revisa tu internet. Si funciona, espera un momento y vuelve a comprobar; luego vuelve a comprobar.',
  },
} as const;

export function PantallaEstado() {
  const salud = useSalud({
    query: {
      refetchInterval: CADA_MS,
      retry: false,
      // Sin esto, con el equipo sin internet la consulta queda en pausa y no avisa.
      networkMode: 'always',
    },
  });

  // Ante un fallo se conservan los datos anteriores: el error manda sobre ellos.
  const cuerpo = salud.isError ? undefined : salud.data?.data;
  // Un intermediario puede responder JSON ajeno al contrato: se trata como sin conexión.
  const estado = salud.isPending
    ? 'comprobando'
    : cuerpo?.estado === 'en_linea' || cuerpo?.estado === 'sin_base'
      ? cuerpo.estado
      : 'sin_conexion';
  const version = estado === 'en_linea' || estado === 'sin_base' ? cuerpo?.version : undefined;
  const vista = VISTAS[estado];

  return (
    <main className="pantalla">
      <header className="encabezado">
        <h1>Ferretería</h1>
        <p>Estado del sistema</p>
      </header>

      <section className="tarjeta" aria-label="Estado del servidor">
        <div role="status">
          <p className="pildora" data-estado={estado}>
            <span className="punto" aria-hidden="true" />
            {vista.titulo}
          </p>
          <p className="detalle">{vista.detalle}</p>
        </div>

        <dl className="dato">
          <dt>Versión del servidor</dt>
          <dd>{version ?? 'No disponible'}</dd>
        </dl>

        <button type="button" className="boton" disabled={salud.isFetching} onClick={() => void salud.refetch()}>
          {salud.isFetching ? 'Comprobando…' : 'Volver a comprobar'}
        </button>
      </section>
    </main>
  );
}
