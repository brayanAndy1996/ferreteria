// Único archivo que habla con la red: el cliente generado pasa todas sus llamadas por aquí.

const ESPERA_MAXIMA_MS = 10_000;

/**
 * Devuelve estado y cuerpo también cuando el servidor responde con error, porque el
 * contrato los describe. Lanza solo si no hubo una respuesta que se pueda leer.
 */
export async function cliente<T>(ruta: string, opciones: RequestInit = {}): Promise<T> {
  const limite = AbortSignal.timeout(ESPERA_MAXIMA_MS);
  const respuesta = await fetch(ruta, {
    ...opciones,
    signal: opciones.signal ? AbortSignal.any([opciones.signal, limite]) : limite,
  });
  const texto = await respuesta.text();
  // Una página de error de un intermediario no es JSON: cae aquí como falta de conexión.
  const data: unknown = texto ? JSON.parse(texto) : undefined;
  return { data, status: respuesta.status, headers: respuesta.headers } as T;
}
