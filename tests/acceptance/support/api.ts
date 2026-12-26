import { expect, type APIRequestContext, type APIResponse } from '@playwright/test';

export const tokenDePrueba = 'token-de-prueba';

// Toda petición lleva un token, para que exigirlo (EN-013) no cambie las pruebas; null lo omite.
export function pedir(
  request: APIRequestContext,
  url: string,
  { metodo = 'GET', token = tokenDePrueba as string | null } = {},
) {
  return request.fetch(url, {
    method: metodo,
    maxRedirects: 0,
    timeout: 8000,
    headers: token === null ? {} : { Authorization: `Bearer ${token}` },
  });
}

export const tipoDe = (respuesta: APIResponse) =>
  respuesta.headers()['content-type']?.split(';')[0];

export async function esperarJson(respuesta: APIResponse) {
  expect(respuesta.status()).toBe(200);
  expect(tipoDe(respuesta)).toBe('application/json');
  return respuesta.json();
}

export type Problema = { type: string; title: string; status: number; detail: string };

export const baseNoDisponible: Problema = {
  type: 'https://akashic.local/problems/database-unavailable',
  title: 'Base de datos no disponible',
  status: 503,
  detail: 'El servicio no puede usar su base de datos.',
};
export const noEncontrado: Problema = {
  type: 'about:blank',
  title: 'No encontrado',
  status: 404,
  detail: 'La ruta no existe.',
};
export const metodoNoPermitido: Problema = {
  type: 'about:blank',
  title: 'Método no permitido',
  status: 405,
  detail: 'La ruta no admite este método.',
};

export async function esperarProblema(respuesta: APIResponse, problema: Problema) {
  expect(respuesta.status()).toBe(problema.status);
  expect(tipoDe(respuesta)).toBe('application/problem+json');
  expect(await respuesta.json()).toEqual(problema);
}

// "¿Está listo?": contesta lo esperado y en 5 s o menos.
export async function esperarListo(request: APIRequestContext, url: string) {
  const inicio = Date.now();
  const respuesta = await pedir(request, `${url}/api/ready`);
  expect(Date.now() - inicio).toBeLessThanOrEqual(5000);
  expect(await esperarJson(respuesta)).toEqual({ status: 'ready' });
}

export async function esperarNoListo(request: APIRequestContext, url: string) {
  const inicio = Date.now();
  const respuesta = await pedir(request, `${url}/api/ready`);
  expect(Date.now() - inicio).toBeLessThanOrEqual(5000);
  await esperarProblema(respuesta, baseNoDisponible);
  return respuesta;
}

export async function esperarVivo(
  request: APIRequestContext,
  url: string,
  token: string | null = tokenDePrueba,
) {
  const cuerpo = await esperarJson(await pedir(request, `${url}/api/health`, { token }));
  expect(cuerpo).toEqual({
    status: 'ok',
    version: expect.stringMatching(
      /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$/,
    ),
  });
}
