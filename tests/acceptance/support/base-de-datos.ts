import { randomUUID } from 'node:crypto';
import { Client } from 'pg';

export const puertoPostgres = Number(process.env.AES_PORT_55433 ?? 55433);

const urlAdmin = (base: string) => `postgres://salud:salud@127.0.0.1:${puertoPostgres}/${base}`;

export async function consultarBase(sql: string, base = 'postgres') {
  const cliente = new Client({ connectionString: urlAdmin(base), connectionTimeoutMillis: 3000 });
  try {
    await cliente.connect();
    return (await cliente.query(sql)).rows;
  } finally {
    await cliente.end();
  }
}

// Base de una sola prueba, con un rol propio cuya clave es un centinela: así se puede comprobar
// que la clave no aparece en ninguna parte. El rol y la base se crean por separado, porque la base
// puede no existir todavía.
export function baseDePrueba() {
  const id = randomUUID().replaceAll('-', '');
  const nombre = `salud_acc_${id}`;
  const clave = `centinela${randomUUID().replaceAll('-', '')}`;
  const cortarSesiones = () =>
    consultarBase(
      `SELECT pg_terminate_backend(pid) FROM pg_stat_activity
       WHERE datname = '${nombre}' AND pid <> pg_backend_pid()`,
    );
  return {
    nombre,
    clave,
    url(puerto = puertoPostgres, esquema = 'postgres') {
      return `${esquema}://${nombre}:${clave}@127.0.0.1:${puerto}/${nombre}`;
    },
    crearRol: () => consultarBase(`CREATE ROLE ${nombre} LOGIN PASSWORD '${clave}'`),
    // Tope de sesiones del rol de Salud: las conexiones que le quedan libres.
    limitarConexiones: (tope: number) =>
      consultarBase(`ALTER ROLE ${nombre} CONNECTION LIMIT ${tope}`),
    crear: () => consultarBase(`CREATE DATABASE ${nombre} OWNER ${nombre}`),
    borrar: () => consultarBase(`DROP DATABASE IF EXISTS ${nombre} WITH (FORCE)`),
    borrarRol: () => consultarBase(`DROP ROLE IF EXISTS ${nombre}`),
    async cortar() {
      await consultarBase(`ALTER DATABASE ${nombre} ALLOW_CONNECTIONS false`);
      await cortarSesiones();
    },
    restablecer: () => consultarBase(`ALTER DATABASE ${nombre} ALLOW_CONNECTIONS true`),
    async soloLectura(activa: boolean) {
      const ajuste = activa ? 'SET default_transaction_read_only = on' : 'RESET ALL';
      await consultarBase(`ALTER DATABASE ${nombre} ${ajuste}`);
      await cortarSesiones();
    },
    tablas: async () =>
      (
        await consultarBase(
          `SELECT schemaname || '.' || tablename AS tabla FROM pg_tables
           WHERE schemaname NOT IN ('pg_catalog', 'information_schema') ORDER BY 1`,
          nombre,
        )
      ).map((fila) => fila.tabla as string),
  };
}
