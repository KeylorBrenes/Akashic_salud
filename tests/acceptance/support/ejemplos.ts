import { expect } from '@playwright/test';
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { TextDecoder } from 'node:util';

export const raizEjemplos = resolve(__dirname, '../../../fuentes/tests/ejemplos');

export function leerEjemplo(ruta: string): string {
  const archivo = resolve(raizEjemplos, ruta);
  expect(existsSync(archivo), `Falta el archivo de ejemplo ${ruta}`).toBe(true);
  return new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(readFileSync(archivo));
}

export function leerCsv(ruta: string) {
  const texto = leerEjemplo(ruta);
  expect(texto, ruta).not.toMatch(/^\uFEFF|[\r"]|\n\n/);
  expect(texto.endsWith('\n'), ruta).toBe(true);
  const [encabezado, ...lineas] = texto.slice(0, -1).split('\n');
  expect(lineas.length, ruta).toBeGreaterThan(0);
  return { encabezado, filas: lineas.map((linea) => linea.split(',')) };
}

export function leerCatalogo() {
  return JSON.parse(leerEjemplo('catalogo.json')) as {
    archivos: { ruta: string; nombre: string }[];
    casos: { id: string; numero: number; titulo: string; archivos: string[]; que_mirar: string }[];
  };
}
