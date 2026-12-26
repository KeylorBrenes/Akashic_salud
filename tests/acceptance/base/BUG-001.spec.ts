import { expect, type APIRequestContext } from '@playwright/test';
import { connect } from 'node:net';
import { esperarListo, pedir } from '../support/api';
import { etiquetasDe } from '../support/etiquetas';
import { test } from '../support/servicio';

const etiquetas = etiquetasDe('BUG-001');

const preguntas = 100;

// Todas las preguntas a la vez. Se resume cuántas dieron cada respuesta: el fallo se lee en una línea.
async function rafaga(request: APIRequestContext, url: string) {
  const respuestas: Record<string, number> = {};
  let masLenta = 0;
  await Promise.all(
    Array.from({ length: preguntas }, async () => {
      const inicio = Date.now();
      const respuesta = await pedir(request, `${url}/api/ready`);
      masLenta = Math.max(masLenta, Date.now() - inicio);
      const texto = `${respuesta.status()} ${await respuesta.text()}`;
      respuestas[texto] = (respuestas[texto] ?? 0) + 1;
    }),
  );
  expect(respuestas).toEqual({ '200 {"status":"ready"}': preguntas });
  expect(masLenta).toBeLessThanOrEqual(5000);
}

test(
  'AC-02 con solo 5 conexiones libres, 100 preguntas a la vez responden todas que está listo, también con la base vacía',
  etiquetas('AC-02'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    await servicio.base.limitarConexiones(5);
    await servicio.iniciar();
    await rafaga(request, servicio.url);
    expect(await servicio.base.tablas()).not.toEqual([]);
    await rafaga(request, servicio.url);
  },
);

test(
  'AC-02 si la base se recrea vacía, la ráfaga con 5 conexiones libres responde lista y la deja al día',
  etiquetas('AC-02'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    await servicio.base.limitarConexiones(5);
    await servicio.iniciar();
    await esperarListo(request, servicio.url);
    const tablas = await servicio.base.tablas();
    expect(tablas).not.toEqual([]);

    await servicio.base.borrar();
    await servicio.base.crear();
    await rafaga(request, servicio.url);
    expect(await servicio.base.tablas()).toEqual(tablas);
  },
);

// Una pregunta por su propia conexión, para poder abandonarla a media respuesta.
function preguntar(puerto: number, bind: string) {
  const conexion = connect(puerto, '127.0.0.1');
  let recibido = '';
  conexion.on('data', (datos) => (recibido += datos));
  const enviada = new Promise<void>((resolver, rechazar) => {
    conexion.on('error', rechazar);
    conexion.write(`GET /api/ready HTTP/1.1\r\nHost: ${bind}\r\nConnection: close\r\n\r\n`, () =>
      resolver(),
    );
  });
  const respuesta = new Promise<string>((resolver) =>
    conexion.on('close', () => resolver(recibido.split('\r\n')[0])),
  );
  return { conexion, enviada, respuesta };
}

test(
  'AC-02 abandonar la mitad de una ráfaga no estropea las preguntas siguientes',
  etiquetas('AC-02'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    await servicio.base.limitarConexiones(5);
    const relevo = await servicio.relevo();
    await servicio.iniciar(servicio.base.url(relevo.puerto));

    relevo.retener();
    const enCurso = relevo.proximoEnvio();
    const abiertas = Array.from({ length: preguntas }, () =>
      preguntar(servicio.puerto, servicio.bind),
    );
    try {
      await Promise.all(abiertas.map((abierta) => abierta.enviada));
      await enCurso;
      // Se abandonan las pares, incluida la primera que se envió.
      for (const abierta of abiertas.filter((_, i) => i % 2 === 0)) abierta.conexion.destroy();
      relevo.soltar();

      const restantes = await Promise.all(
        abiertas.filter((_, i) => i % 2 === 1).map((abierta) => abierta.respuesta),
      );
      expect([...new Set(restantes)]).toEqual(['HTTP/1.1 200 OK']);
      await rafaga(request, servicio.url);
    } finally {
      for (const abierta of abiertas) abierta.conexion.destroy();
    }
  },
);

// Cada trozo del valor es reconocible: ninguno puede aparecer en lo que Salud escribe.
const secretos = ['usuariozzz', 'clavezzz', 'basezzz', 'valorzzz', 'postgres://'];

const desconocidas: { caso: string; opciones: string; trozos: string[] }[] = [
  { caso: 'un nombre mal escrito', opciones: 'sslmod=valorzzz', trozos: ['sslmod'] },
  {
    caso: 'antes de una conocida cuyo valor lleva ?',
    opciones: 'sslmod=valorzzz&application_name=nombrezzz?b',
    trozos: ['sslmod', 'nombrezzz'],
  },
  {
    caso: 'después de una conocida cuyo valor lleva =',
    opciones: 'application_name=nombrezzz=b&sslmod=valorzzz',
    trozos: ['sslmod', 'nombrezzz'],
  },
  { caso: 'una opción sin valor', opciones: 'sslmod', trozos: ['sslmod'] },
  { caso: 'una opción con el valor vacío', opciones: 'sslmod=', trozos: ['sslmod'] },
  { caso: 'un nombre conocido en mayúsculas', opciones: 'SSLMODE=valorzzz', trozos: ['SSLMODE'] },
  {
    caso: 'un nombre conocido con algo de más',
    opciones: 'sslmode_=valorzzz',
    trozos: ['sslmode_'],
  },
  {
    caso: 'un nombre mal escrito y codificado',
    opciones: 'ssl%6Dod=valorzzz',
    trozos: ['ssl%6Dod', 'sslmod'],
  },
  { caso: 'options[ sin cerrar', opciones: 'options%5Bnombrezzz=valorzzz', trozos: ['nombrezzz'] },
  {
    caso: 'options[nombre] con texto tras el corchete',
    opciones: 'options[statement_timeout]x=valorzzz',
    trozos: ['statement_timeout'],
  },
  {
    caso: 'un nombre que empieza como options',
    opciones: 'optionsx=valorzzz',
    trozos: ['optionsx'],
  },
];

for (const { caso, opciones, trozos } of desconocidas) {
  test(
    `AC-03 con ${caso}, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor`,
    etiquetas('AC-03'),
    async ({ servicio }) => {
      // La base no contesta y el puerto de Salud está ocupado: el rechazo va antes que ambos.
      const relevo = await servicio.relevo();
      relevo.retener();
      await servicio.ocuparPuerto();
      const proceso = servicio.lanzar({
        SALUD_BIND: servicio.bind,
        DATABASE_URL: `postgres://usuariozzz:clavezzz@127.0.0.1:${relevo.puerto}/basezzz?${opciones}`,
      });

      expect(await proceso.fin()).toEqual({ codigo: 2, senal: null });
      expect(proceso.salida.stderr).toContain('DATABASE_URL');
      for (const trozo of [...secretos, ...trozos]) {
        expect(proceso.salida.stderr + proceso.salida.stdout).not.toContain(trozo);
      }
    },
  );
}
