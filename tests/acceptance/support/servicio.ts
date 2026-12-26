import { test as base, expect } from '@playwright/test';
import { spawn, type ChildProcess } from 'node:child_process';
import { once } from 'node:events';
import { connect, createServer } from 'node:net';
import { baseDePrueba } from './base-de-datos';
import { exigirBinario } from './binario';
import { abrirRelevo } from './relevo';

export type Entorno = { SALUD_BIND?: string; DATABASE_URL?: string };
export type Proceso = {
  hijo: ChildProcess;
  salida: { stdout: string; stderr: string };
  // Código y señal con que terminó; falla si sigue corriendo al vencer el plazo.
  fin(): Promise<{ codigo: number | null; senal: NodeJS.Signals | null }>;
};
export type Servicio = {
  bind: string;
  url: string;
  puerto: number;
  base: ReturnType<typeof baseDePrueba>;
  lanzar(entorno: Entorno): Proceso;
  // Lanza Salud en su puerto con esa base y espera a que responda que está vivo.
  iniciar(databaseUrl?: string): Promise<Proceso>;
  relevo(): ReturnType<typeof abrirRelevo>;
  ocuparPuerto(): Promise<void>;
  aceptaConexiones(): Promise<boolean>;
};

const plazo = 10000;

export const test = base.extend<{ servicio: Servicio }>({
  servicio: async ({ request }, use, info) => {
    const puerto = Number(process.env.AES_PORT_5090 ?? 5090) + 1 + info.parallelIndex;
    const bind = `127.0.0.1:${puerto}`;
    const url = `http://${bind}`;
    const datos = baseDePrueba();
    const procesos: Proceso[] = [];
    const limpiezas: (() => unknown)[] = [];
    let conRol = false;

    function lanzar(entorno: Entorno) {
      const env: NodeJS.ProcessEnv = { ...process.env };
      delete env.SALUD_BIND;
      delete env.DATABASE_URL;
      const hijo = spawn(exigirBinario(), [], {
        env: { ...env, ...entorno },
        stdio: ['ignore', 'pipe', 'pipe'],
      });
      const salida = { stdout: '', stderr: '' };
      hijo.stdout.on('data', (texto) => (salida.stdout += texto));
      hijo.stderr.on('data', (texto) => (salida.stderr += texto));
      const cerrado = once(hijo, 'close');
      const proceso: Proceso = {
        hijo,
        salida,
        async fin() {
          if (hijo.exitCode === null && hijo.signalCode === null) {
            await once(hijo, 'exit', { signal: AbortSignal.timeout(plazo) }).catch(() => {
              throw new Error(`Salud sigue corriendo después de ${plazo} ms`);
            });
          }
          await cerrado;
          return { codigo: hijo.exitCode, senal: hijo.signalCode };
        },
      };
      procesos.push(proceso);
      return proceso;
    }

    async function iniciar(databaseUrl = datos.url()) {
      // Otro proceso en el puerto contestaría en lugar de Salud.
      expect(await aceptaConexiones(), `El puerto ${puerto} ya está ocupado`).toBe(false);
      const proceso = lanzar({ SALUD_BIND: bind, DATABASE_URL: databaseUrl });
      await expect
        .poll(
          async () => {
            if (proceso.hijo.exitCode !== null) return `terminó: ${proceso.salida.stderr}`;
            const respuesta = await request
              .get(`${url}/api/health`, { timeout: 1500 })
              .catch(() => null);
            return respuesta?.status();
          },
          { timeout: plazo },
        )
        .toBe(200);
      return proceso;
    }

    async function relevo() {
      const abierto = await abrirRelevo();
      limpiezas.push(abierto.cerrar);
      return abierto;
    }

    async function ocuparPuerto() {
      const ocupante = createServer();
      ocupante.listen(puerto, '127.0.0.1');
      await once(ocupante, 'listening');
      limpiezas.push(() => ocupante.close());
    }

    const aceptaConexiones = () =>
      new Promise<boolean>((resolver) => {
        const prueba = connect(puerto, '127.0.0.1');
        prueba.on('connect', () => {
          prueba.destroy();
          resolver(true);
        });
        prueba.on('error', () => resolver(false));
      });

    // El rol se crea solo si el binario existe: sin él no hay PostgreSQL que preparar.
    exigirBinario();
    try {
      await datos.crearRol();
      conRol = true;
      await use({
        bind,
        url,
        puerto,
        base: datos,
        lanzar,
        iniciar,
        relevo,
        ocuparPuerto,
        aceptaConexiones,
      });
    } finally {
      for (const proceso of procesos) {
        if (proceso.hijo.exitCode === null && proceso.hijo.signalCode === null) {
          proceso.hijo.kill('SIGKILL');
          await proceso.fin();
        }
      }
      for (const limpiar of limpiezas) await limpiar();
      if (conRol) {
        await datos.borrar();
        await datos.borrarRol();
      }
    }
  },
});
