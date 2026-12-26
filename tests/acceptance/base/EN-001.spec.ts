import { expect } from '@playwright/test';
import { once } from 'node:events';
import { connect } from 'node:net';
import {
  baseNoDisponible,
  esperarJson,
  esperarListo,
  esperarNoListo,
  esperarProblema,
  esperarVivo,
  metodoNoPermitido,
  noEncontrado,
  pedir,
} from '../support/api';
import { puertoPostgres } from '../support/base-de-datos';
import { etiquetasDe } from '../support/etiquetas';
import { test, type Entorno, type Proceso } from '../support/servicio';

const etiquetas = etiquetasDe('EN-001');

// La clave de la base no aparece ni en la respuesta ni en lo que Salud escribe.
function sinSecretos(texto: string, proceso: Proceso, clave: string) {
  expect(texto).not.toContain(clave);
  expect(texto).not.toContain('postgres://');
  expect(proceso.salida.stdout + proceso.salida.stderr).not.toContain(clave);
}

test(
  'AC-01 vivo responde que sí e indica la versión, con token o sin él',
  etiquetas('AC-01'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    await servicio.iniciar();
    await esperarVivo(request, servicio.url);
    await esperarVivo(request, servicio.url, null);
    await esperarVivo(request, servicio.url, 'token-que-nadie-emitio');
  },
);

test(
  'AC-02 con la base al día responde que está listo, con token o sin él, y sigue listo tras reiniciar',
  etiquetas('AC-02'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    const primero = await servicio.iniciar();
    await esperarListo(request, servicio.url);
    expect(await servicio.base.tablas()).not.toEqual([]);
    for (const token of [null, 'token-que-nadie-emitio']) {
      const respuesta = await pedir(request, `${servicio.url}/api/ready`, { token });
      expect(await esperarJson(respuesta)).toEqual({ status: 'ready' });
    }

    primero.hijo.kill('SIGTERM');
    expect(await primero.fin()).toEqual({ codigo: 0, senal: null });
    await servicio.iniciar();
    await esperarListo(request, servicio.url);
  },
);

test(
  'AC-02 una base nueva que no deja ponerse al día no está lista, y lo está cuando ya deja',
  etiquetas('AC-02'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    await servicio.base.soloLectura(true);
    const proceso = await servicio.iniciar();
    await esperarNoListo(request, servicio.url);
    await esperarVivo(request, servicio.url);

    await servicio.base.soloLectura(false);
    await esperarListo(request, servicio.url);
    expect(proceso.hijo.exitCode).toBeNull();
  },
);

test(
  'AC-03 sin base sigue vivo, dice que no está listo y está listo en la pregunta siguiente a que aparezca',
  etiquetas('AC-03'),
  async ({ servicio, request }) => {
    const url = servicio.base.url(puertoPostgres, 'postgresql');
    const proceso = await servicio.iniciar(url);
    await esperarVivo(request, servicio.url);
    const respuesta = await esperarNoListo(request, servicio.url);
    const texto = (await respuesta.text()) + JSON.stringify(respuesta.headers());
    sinSecretos(texto, proceso, servicio.base.clave);
    expect(texto).not.toContain(servicio.base.nombre);
    await esperarVivo(request, servicio.url);

    await servicio.base.crear();
    await esperarListo(request, servicio.url);
    expect(proceso.hijo.exitCode).toBeNull();
  },
);

test(
  'AC-03 varias preguntas a la vez, recién aparecida la base, responden todas que está listo',
  etiquetas('AC-03'),
  async ({ servicio, request }) => {
    await servicio.iniciar();
    await esperarNoListo(request, servicio.url);
    await servicio.base.crear();
    await Promise.all(Array.from({ length: 8 }, () => esperarListo(request, servicio.url)));
    await esperarListo(request, servicio.url);
  },
);

test(
  'AC-03 con una base que acepta la conexión y no contesta, dice a tiempo que no está listo',
  etiquetas('AC-03'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    const relevo = await servicio.relevo();
    relevo.retener();
    const proceso = await servicio.iniciar(servicio.base.url(relevo.puerto));
    await esperarVivo(request, servicio.url);
    const respuesta = await esperarNoListo(request, servicio.url);
    sinSecretos(await respuesta.text(), proceso, servicio.base.clave);
    await esperarVivo(request, servicio.url);

    relevo.soltar();
    await esperarListo(request, servicio.url);
  },
);

test(
  'AC-04 cada vez que la base falta dice que no está listo, y que sí cuando vuelve, sin reiniciar',
  etiquetas('AC-04'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    const proceso = await servicio.iniciar();
    await esperarListo(request, servicio.url);

    for (let vuelta = 0; vuelta < 2; vuelta++) {
      await servicio.base.cortar();
      const respuesta = await esperarNoListo(request, servicio.url);
      sinSecretos(await respuesta.text(), proceso, servicio.base.clave);
      await esperarNoListo(request, servicio.url);
      await esperarVivo(request, servicio.url);

      await servicio.base.restablecer();
      await esperarListo(request, servicio.url);
      await esperarVivo(request, servicio.url);
    }
    expect(proceso.hijo.exitCode).toBeNull();
  },
);

test(
  'AC-04 si la base se cayó y volvió sin que nadie preguntara, la primera pregunta ya responde listo',
  etiquetas('AC-04'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    await servicio.iniciar();
    await Promise.all(Array.from({ length: 8 }, () => esperarListo(request, servicio.url)));
    await servicio.base.cortar();
    await servicio.base.restablecer();
    await esperarListo(request, servicio.url);
  },
);

test(
  'AC-04 si la base vuelve vacía, la pone al día antes de responder que está listo',
  etiquetas('AC-04'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    const proceso = await servicio.iniciar();
    await esperarListo(request, servicio.url);
    const tablas = await servicio.base.tablas();
    expect(tablas).not.toEqual([]);

    await servicio.base.borrar();
    await esperarNoListo(request, servicio.url);
    await servicio.base.crear();
    await esperarListo(request, servicio.url);
    expect(await servicio.base.tablas()).toEqual(tablas);
    expect(proceso.hijo.exitCode).toBeNull();
  },
);

test(
  'AC-04 si una base que funcionaba deja de contestar, dice a tiempo que no está listo y se recupera',
  etiquetas('AC-04'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    const relevo = await servicio.relevo();
    const proceso = await servicio.iniciar(servicio.base.url(relevo.puerto));
    await esperarListo(request, servicio.url);

    relevo.retener();
    await esperarNoListo(request, servicio.url);
    await esperarNoListo(request, servicio.url);
    await esperarVivo(request, servicio.url);

    relevo.soltar();
    await esperarListo(request, servicio.url);
    expect(proceso.hijo.exitCode).toBeNull();
  },
);

test(
  'AC-05 entrega la descripción en OpenAPI 3 con las consultas de vivo y listo',
  etiquetas('AC-05'),
  async ({ servicio, request }) => {
    await servicio.base.crear();
    await servicio.iniciar();
    for (const token of ['token-que-nadie-emitio', null]) {
      const respuesta = await pedir(request, `${servicio.url}/api/openapi.json`, { token });
      const descripcion = await esperarJson(respuesta);
      expect(descripcion.openapi).toMatch(/^3\.\d+\.\d+$/);
      expect(descripcion.paths['/api/health']?.get?.responses).toHaveProperty('200');
      expect(descripcion.paths['/api/ready']?.get?.responses).toHaveProperty('200');
    }
  },
);

test(
  'AC-06 lo que no existe recibe el error de no encontrado, con cualquier método',
  etiquetas('AC-06'),
  async ({ servicio, request }) => {
    await servicio.iniciar();
    const rutas = ['/noexiste', '/api/healt', '/api/health/', '/api/ready/', '/v1/x'];
    for (const ruta of rutas) {
      await test.step(`GET ${ruta}`, async () => {
        await esperarProblema(await pedir(request, servicio.url + ruta), noEncontrado);
      });
    }
    for (const [metodo, ruta] of [
      ['POST', '/noexiste'],
      ['DELETE', '/api/health/'],
    ]) {
      await test.step(`${metodo} ${ruta}`, async () => {
        const respuesta = await pedir(request, servicio.url + ruta, { metodo });
        await esperarProblema(respuesta, noEncontrado);
      });
    }
  },
);

test(
  'AC-06 un método que la ruta no admite recibe su error y dice cuál sí admite',
  etiquetas('AC-06'),
  async ({ servicio, request }) => {
    await servicio.iniciar();
    for (const ruta of ['/api/health', '/api/ready', '/api/openapi.json']) {
      for (const metodo of ['POST', 'PUT', 'DELETE']) {
        await test.step(`${metodo} ${ruta}`, async () => {
          const respuesta = await pedir(request, servicio.url + ruta, { metodo });
          await esperarProblema(respuesta, metodoNoPermitido);
          expect(respuesta.headers()['allow']?.split(/\s*,\s*/)).toContain('GET');
        });
      }
    }
  },
);

// Cada valor malo lleva trozos reconocibles: ninguno puede aparecer en lo que Salud escribe.
const secretos = ['usuariozzz', 'clavezzz', 'maquinazzz', 'basezzz'];
const urlBuena = `postgres://${secretos[0]}:${secretos[1]}@127.0.0.1:${puertoPostgres}/${secretos[3]}`;
const malas: { dato: keyof Entorno; caso: string; valor?: string; trozos: string[] }[] = [
  { dato: 'DATABASE_URL', caso: 'falta', trozos: [] },
  { dato: 'DATABASE_URL', caso: 'está vacía', valor: '', trozos: [] },
  {
    dato: 'DATABASE_URL',
    caso: 'es de otra base de datos',
    valor: 'mysql://usuariozzz:clavezzz@maquinazzz/basezzz',
    trozos: secretos,
  },
  {
    dato: 'DATABASE_URL',
    caso: 'no es una URL',
    valor: 'usuariozzz clavezzz maquinazzz basezzz',
    trozos: secretos,
  },
  {
    dato: 'DATABASE_URL',
    caso: 'tiene un puerto mal escrito',
    valor: 'postgres://usuariozzz:clavezzz@maquinazzz:puertozzz/basezzz',
    trozos: [...secretos, 'puertozzz'],
  },
  { dato: 'SALUD_BIND', caso: 'está vacía', valor: '', trozos: [] },
  { dato: 'SALUD_BIND', caso: 'no trae puerto', valor: '203.0.113.77', trozos: ['203.0.113'] },
  {
    dato: 'SALUD_BIND',
    caso: 'trae un nombre en vez de una dirección IP',
    valor: 'maquinazzz:47123',
    trozos: ['maquinazzz', '47123'],
  },
  {
    dato: 'SALUD_BIND',
    caso: 'trae un puerto fuera de rango',
    valor: '203.0.113.77:70123',
    trozos: ['203.0.113', '70123'],
  },
  { dato: 'SALUD_BIND', caso: 'es un texto cualquiera', valor: 'textozzz', trozos: ['textozzz'] },
];

for (const { dato, caso, valor, trozos } of malas) {
  test(
    `AC-07 si ${dato} ${caso}, no arranca y dice cuál corregir sin mostrar su valor`,
    etiquetas('AC-07'),
    async ({ servicio }) => {
      const entorno: Entorno = { SALUD_BIND: servicio.bind, DATABASE_URL: urlBuena };
      if (valor === undefined) delete entorno[dato];
      else entorno[dato] = valor;
      // Con el puerto ocupado, llegar a abrirlo daría otro error: la configuración va antes.
      if (dato === 'DATABASE_URL') await servicio.ocuparPuerto();

      const proceso = servicio.lanzar(entorno);
      expect(await proceso.fin()).toEqual({ codigo: 2, senal: null });
      expect(proceso.salida.stderr).toContain(dato);
      for (const trozo of trozos) {
        expect(proceso.salida.stderr + proceso.salida.stdout).not.toContain(trozo);
      }
    },
  );
}

for (const senal of ['SIGTERM', 'SIGINT'] as const) {
  for (const conBase of [true, false]) {
    test(
      `AC-08 con ${senal} se cierra por su cuenta y sin error, ${conBase ? 'con' : 'sin'} su base`,
      etiquetas('AC-08'),
      async ({ servicio, request }) => {
        if (conBase) await servicio.base.crear();
        const proceso = await servicio.iniciar();
        if (conBase) await esperarListo(request, servicio.url);
        else await esperarNoListo(request, servicio.url);

        proceso.hijo.kill(senal);
        expect(await proceso.fin()).toEqual({ codigo: 0, senal: null });
        expect(await servicio.aceptaConexiones()).toBe(false);
      },
    );
  }
}

test(
  'AC-08 una conexión abierta y sin uso no le impide cerrarse',
  etiquetas('AC-08'),
  async ({ servicio }) => {
    await servicio.base.crear();
    const proceso = await servicio.iniciar();
    const conexion = connect(servicio.puerto, '127.0.0.1');
    conexion.on('error', () => {});
    try {
      conexion.write(`GET /api/health HTTP/1.1\r\nHost: ${servicio.bind}\r\n\r\n`);
      const [primero] = await once(conexion, 'data', { signal: AbortSignal.timeout(5000) });
      expect(String(primero)).toContain('HTTP/1.1 200');

      proceso.hijo.kill('SIGTERM');
      expect(await proceso.fin()).toEqual({ codigo: 0, senal: null });
    } finally {
      conexion.destroy();
    }
  },
);

for (const vuelveLaBase of [true, false]) {
  const titulo = vuelveLaBase
    ? 'AC-08 termina de contestar la pregunta en curso antes de cerrarse'
    : 'AC-08 con la base muda, contesta la pregunta en curso y se cierra';
  test(titulo, etiquetas('AC-08'), async ({ servicio, request }) => {
    await servicio.base.crear();
    const relevo = await servicio.relevo();
    const proceso = await servicio.iniciar(servicio.base.url(relevo.puerto));
    await esperarListo(request, servicio.url);

    relevo.retener();
    const enCurso = relevo.proximoEnvio();
    const respuesta = pedir(request, `${servicio.url}/api/ready`);
    respuesta.catch(() => {});
    await enCurso;
    proceso.hijo.kill('SIGTERM');

    if (vuelveLaBase) {
      // Dejar de aceptar conexiones prueba que la señal ya llegó, con la pregunta aún abierta.
      await expect.poll(servicio.aceptaConexiones).toBe(false);
      relevo.soltar();
      expect(await esperarJson(await respuesta)).toEqual({ status: 'ready' });
    } else {
      await esperarProblema(await respuesta, baseNoDisponible);
    }
    expect(await proceso.fin()).toEqual({ codigo: 0, senal: null });
  });
}
