import { once } from 'node:events';
import { connect, createServer, type AddressInfo, type Socket } from 'node:net';
import { puertoPostgres } from './base-de-datos';

// Relevo TCP entre Salud y PostgreSQL. Retenido, acepta conexiones y no deja pasar ni un byte, en
// ningún sentido; al soltarlo entrega lo retenido, en orden.
export async function abrirRelevo() {
  let retenido = false;
  let pendientes: (() => void)[] = [];
  let avisar: (() => void) | undefined;
  const conexiones = new Set<Socket>();

  const pasar = (destino: Socket, datos: Buffer | string) => {
    const escribir = () => {
      if (!destino.destroyed) destino.write(datos);
    };
    if (retenido) pendientes.push(escribir);
    else escribir();
  };

  const servidor = createServer((cliente) => {
    const postgres = connect(puertoPostgres, '127.0.0.1');
    for (const [origen, destino] of [
      [cliente, postgres],
      [postgres, cliente],
    ]) {
      conexiones.add(origen);
      origen.on('data', (datos) => {
        pasar(destino, datos);
        if (origen === cliente) avisar?.();
      });
      origen.on('error', () => destino.destroy());
      origen.on('close', () => destino.destroy());
    }
  });
  servidor.listen(0, '127.0.0.1');
  await once(servidor, 'listening');

  return {
    puerto: (servidor.address() as AddressInfo).port,
    retener() {
      retenido = true;
    },
    soltar() {
      retenido = false;
      for (const escribir of pendientes) escribir();
      pendientes = [];
    },
    // Se cumple cuando Salud manda algo por el relevo a partir de ahora.
    proximoEnvio: () => new Promise<void>((resolver) => (avisar = resolver)),
    cerrar() {
      for (const conexion of conexiones) conexion.destroy();
      servidor.close();
    },
  };
}
