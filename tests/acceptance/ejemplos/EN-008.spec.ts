import { expect, test } from '@playwright/test';
import { readdirSync } from 'node:fs';
import { etiquetasDe } from '../support/etiquetas';
import { leerCatalogo, leerCsv, leerEjemplo, raizEjemplos } from '../support/ejemplos';

const senales = {
  'Heart rate': 'Heart rate,Source',
  Steps: 'Steps',
  'Oxygen saturation': 'Oxygen saturation',
};
const periodos = ['2019.11.19', '2019.11.20', '47-2019', 'November 2019', 'September 2019'];
const diasSueno = [
  '2019.10.15 23:52:00',
  '2019.11.19 00:26:00',
  '2019.11.21 14:10:00',
  '2019.11.22 00:31:00',
  '2019.11.23 13.35',
  '47-2019',
];
const actividades = [
  'WALKING 2019.08.03 07.12',
  'CYCLING 2019.08.05 16.40',
  'RUNNING 2019.11.19 17.20',
  'WALKING 2019.11.23 08.05',
];
const encabezadoActividad =
  'Source app,Activity type,Activity name,Date,Time,Elapsed time,Active time,Distance (km)';
const extensionActividad =
  ',Calories (kcal),Steps,Average heart rate,Max heart rate,Average speed,Max speed,Main Stroke,Number of strokes,Number of laps';

function entradaDeEjemplo(carpeta: string, periodo: string) {
  const nombre =
    carpeta === 'Activities' ? periodo + '.csv' : carpeta + ' ' + periodo + ' Huawei Health.csv';
  return { nombre, ruta: 'health_sync/Health Sync ' + carpeta + '/' + nombre.replaceAll(':', '-') };
}

const grupos = Object.keys(senales).map((senal) =>
  periodos.map((periodo) => entradaDeEjemplo(senal, periodo)),
);
const sueno = diasSueno.map((dia) => entradaDeEjemplo('Sleep', dia));
const resumenes = actividades.map((nombre) => entradaDeEjemplo('Activities', nombre));
const archivos = [...grupos.flat(), ...sueno, ...resumenes];
const etiquetasDelItem = etiquetasDe('EN-008');
const etiquetasAdversariales = (criterio: string) => ({
  tag: [...etiquetasDelItem(criterio).tag, '@adversarial'],
});
const fases = ['awake', 'deep', 'light', 'rem'];

function instante(fecha: string) {
  return Date.parse(fecha.slice(0, 10).replaceAll('.', '-') + 'T' + fecha.slice(11) + 'Z');
}

function comprobarValorNumerico(
  valor: string,
  minimo: number,
  maximo: number,
  formato = /^(?:0|[1-9]\d*)$/,
) {
  expect(valor).toMatch(formato);
  expect(Number(valor)).toBeGreaterThanOrEqual(minimo);
  expect(Number(valor)).toBeLessThanOrEqual(maximo);
}

test(
  'AC-01 Los archivos del reloj respetan la forma de Health Sync',
  etiquetasAdversariales('AC-01'),
  () => {
    for (const { ruta, nombre } of archivos) {
      const { encabezado, filas } = leerCsv(ruta);
      const columnaActividad = resumenes.findIndex((entrada) => entrada.ruta === ruta);
      const esActividad = columnaActividad >= 0;
      const senal = nombre.slice(0, nombre.indexOf(' 2019'));
      const clave = Object.keys(senales).find((tipo) => nombre.startsWith(tipo + ' '));
      const campos = nombre.startsWith('Sleep ')
        ? 'Duration in seconds,Sleep stage'
        : senales[clave as keyof typeof senales];
      const esperado = esActividad
        ? encabezadoActividad + (columnaActividad >= 2 ? extensionActividad : '')
        : 'Date,Time,' + campos;
      expect(encabezado, ruta).toBe(esperado);
      let anterior = '';
      for (const fila of filas) {
        expect(fila, ruta).toHaveLength(esperado.split(',').length);
        expect(
          fila.map((campo) => campo.trim()),
          ruta,
        ).toEqual(fila);
        const [fecha, hora, valor, extra] = fila.slice(esActividad ? 3 : 0);
        expect(fecha, ruta).toMatch(/^\d{4}\.\d{2}\.\d{2} \d{2}:\d{2}:\d{2}$/);
        const marca = instante(fecha);
        expect(Number.isFinite(marca), ruta).toBe(true);
        expect(new Date(marca).toISOString().slice(0, 19), ruta).toBe(
          fecha.replaceAll('.', '-').replace(' ', 'T'),
        );
        expect(hora, ruta).toBe(fecha.slice(11));
        expect(fecha > anterior, ruta).toBe(true);
        anterior = fecha;
        if (esActividad) {
          expect(hora.slice(6), ruta).not.toBe('00');
          expect(fila[1], ruta).toBe(senal);
        } else {
          expect(hora, ruta).toMatch(/:00$/);
          if (clave === 'Heart rate') {
            comprobarValorNumerico(valor, 40, 190);
            expect(extra, ruta).toBe('');
          } else if (clave === 'Steps') {
            comprobarValorNumerico(valor, 1, 200);
          } else if (clave === 'Oxygen saturation') {
            comprobarValorNumerico(valor, 85, 100, /^(?:0|[1-9]\d*)\.\d$/);
          } else {
            comprobarValorNumerico(valor, 1, Infinity);
            expect(Number(valor) % 60, ruta).toBe(0);
            expect(fases, ruta).toContain(extra);
          }
        }
      }
    }
  },
);

function porDia(ruta: string) {
  const dias = new Map<string, string[][]>();
  for (const fila of leerCsv(ruta).filas) {
    const dia = fila[0].slice(0, 10);
    const filas = dias.get(dia) ?? [];
    filas.push(fila);
    dias.set(dia, filas);
  }
  return dias;
}

function fechas(mes: string, primero: number, ultimo: number) {
  return Array.from(
    { length: ultimo - primero + 1 },
    (_, indice) => '2019.' + mes + '.' + String(primero + indice).padStart(2, '0'),
  );
}

test(
  'AC-02 El mismo dato del reloj coincide entre períodos y septiembre solo es mensual',
  etiquetasAdversariales('AC-02'),
  () => {
    const esperados = [
      fechas('11', 19, 19),
      fechas('11', 20, 20),
      fechas('11', 18, 24),
      fechas('11', 1, 30),
      fechas('09', 1, 30),
    ];
    for (const grupo of grupos) {
      const series = grupo.map(({ ruta }, indice) => {
        const dias = porDia(ruta);
        expect([...dias.keys()].sort(), ruta).toEqual(esperados[indice]);
        return dias;
      });
      for (const [indice, dias] of series.slice(0, 3).entries()) {
        for (const [dia, filas] of dias) {
          expect(filas, grupo[indice].ruta + ' — ' + dia).toEqual(series[3].get(dia));
        }
      }
    }
  },
);

function bloquesSueno(ruta: string) {
  const bloques: string[][][] = [];
  let fin = -Infinity;
  for (const fila of leerCsv(ruta).filas) {
    const inicio = instante(fila[0]);
    const hueco = inicio - fin;
    expect(hueco === 0 || hueco >= 30 * 60_000, ruta + ' — ' + fila[0]).toBe(true);
    if (hueco !== 0) bloques.push([]);
    bloques.at(-1)!.push(fila);
    fin = inicio + Number(fila[2]) * 1000;
  }
  return bloques;
}

function esNoche(bloque: string[][]) {
  const duracion = bloque.reduce((suma, fila) => suma + Number(fila[2]), 0);
  return (
    bloque.length >= 6 &&
    fases.every((fase) => bloque.some((fila) => fila[3] === fase)) &&
    duracion >= 4 * 3600 &&
    duracion <= 10 * 3600
  );
}

const esSiesta = (bloque: string[][]) => bloque.length === 1 && bloque[0][3] === 'light';

test(
  'AC-03 El sueño conserva las noches y siestas de los diarios y del semanal',
  etiquetasAdversariales('AC-03'),
  () => {
    const [octubre, diario19, diario21, diario22, diario23, semanal] = sueno.map(
      ({ ruta }, indice) => {
        const bloques = bloquesSueno(ruta);
        if (indice < 5) {
          const inicio = diasSueno[indice].replace('13.35', '13:35');
          expect(bloques[0][0][0].slice(0, inicio.length), ruta).toBe(inicio);
        }
        return bloques;
      },
    );
    expect(
      octubre.map((bloque) => bloque[0][0].slice(0, 10)),
      'Caso 3',
    ).toEqual(fechas('10', 15, 17));
    expect(octubre.every(esNoche), 'Caso 3').toBe(true);
    expect(diario19, sueno[1].ruta).toHaveLength(1);
    expect(esNoche(diario19[0]), sueno[1].ruta).toBe(true);
    expect(diario22, sueno[3].ruta).toHaveLength(1);
    expect(esNoche(diario22[0]), sueno[3].ruta).toBe(true);
    expect(
      diario22[0].every((fila) => fila[0].startsWith('2019.11.22 ')),
      sueno[3].ruta,
    ).toBe(true);
    expect(diario21, sueno[2].ruta).toHaveLength(1);
    expect(diario23, sueno[4].ruta).toHaveLength(1);
    expect(esSiesta(diario21[0]), 'Caso 5 — siesta del 21').toBe(true);
    expect(esSiesta(diario23[0]), 'Caso 5 — siesta del 23').toBe(true);
    expect(Number(diario21[0][0][2]), 'Caso 5 — siesta del 21').toBeGreaterThan(7200);
    expect(Number(diario23[0][0][2]), 'Caso 5 — siesta del 23').toBeLessThan(7200);

    const otrasFilas = [diario19, diario21, diario22, diario23, semanal].flat(2);
    expect(
      otrasFilas.some((fila) => fechas('10', 15, 17).includes(fila[0].slice(0, 10))),
      'Caso 3 — fechas exclusivas',
    ).toBe(false);
    expect(semanal, 'Bloques del semanal').toHaveLength(9);
    const noches = semanal.filter(esNoche);
    const siestas = semanal.filter(esSiesta);
    const inicios = noches.map((bloque) => bloque[0][0]);
    expect(
      inicios.map((fecha) => fecha.slice(0, 10)),
      'Noches del semanal',
    ).toEqual([18, 19, 20, 21, 23, 24, 24].map((dia) => '2019.11.' + dia));
    expect(
      inicios.slice(0, 6).every((fecha) => fecha.slice(11) < '03:00:00'),
      'Noches de madrugada',
    ).toBe(true);
    expect(inicios[6], 'Caso 9 — última noche').toMatch(/^2019\.11\.24 (22|23):/);
    expect(noches[1], 'Caso 4 — noche del 19').toEqual([
      ['2019.11.19 00:14:00', '00:14:00', '720', 'light'],
      ...diario19[0],
    ]);
    expect(siestas, 'Caso 5 — siestas del semanal').toEqual([diario21[0], diario23[0]]);
    const filas = semanal.flat();
    expect(
      filas.every(
        (fila) => fila[0].slice(0, 10) >= '2019.11.18' && fila[0].slice(0, 10) <= '2019.11.25',
      ),
      sueno[5].ruta,
    ).toBe(true);
    expect(
      filas.some((fila) => fila[0].startsWith('2019.11.22 ')),
      'Caso 8 — noche ausente',
    ).toBe(false);
    const lunes = filas.filter((fila) => fila[0].startsWith('2019.11.25 '));
    const ultimoTramo = noches[6].at(-1)!;
    const fin = new Date(instante(ultimoTramo[0]) + Number(ultimoTramo[2]) * 1000);
    expect(fin.toISOString().slice(0, 10), 'Caso 9 — fin de la última noche').toBe('2019-11-25');
    expect(lunes.length, 'Caso 9 — filas del lunes').toBeGreaterThan(0);
    expect(lunes, 'Caso 9 — filas de la última noche').toEqual(
      noches[6].filter((fila) => fila[0].startsWith('2019.11.25 ')),
    );
  },
);

test(
  'AC-04 Las actividades de 8 y 17 columnas conservan la distancia y la velocidad ausente',
  etiquetasAdversariales('AC-04'),
  () => {
    for (const [indice, { ruta }] of resumenes.entries()) {
      const { filas } = leerCsv(ruta);
      expect(filas, ruta).toHaveLength(1);
      const esLargo = indice >= 2;
      const fila = filas[0];
      expect(fila, ruta).toHaveLength(esLargo ? 17 : 8);
      const [
        origen,
        tipo,
        nombre,
        fecha,
        ,
        total,
        activo,
        distancia,
        calorias,
        pasos,
        promedio,
        maximo,
        velocidad,
        velocidadMaxima,
        estilo,
        brazadas,
        vueltas,
      ] = fila;
      const [tipoEsperado, dia, minuto] = actividades[indice].split(' ');
      expect([origen, tipo, nombre, fecha.slice(0, 16)], ruta).toEqual([
        'null',
        tipoEsperado,
        'null',
        dia + ' ' + minuto.replace('.', ':'),
      ]);
      comprobarValorNumerico(total, 1, Infinity);
      comprobarValorNumerico(activo, 1, Number(total));
      comprobarValorNumerico(distancia, Number.MIN_VALUE, Infinity, /^(?:0|[1-9]\d*)\.\d{1,2}$/);
      if (esLargo) {
        comprobarValorNumerico(calorias, Number.MIN_VALUE, Infinity, /^(?:0|[1-9]\d*)\.\d$/);
        comprobarValorNumerico(pasos, 1, Infinity);
        comprobarValorNumerico(maximo, 40, 190);
        comprobarValorNumerico(promedio, 40, Number(maximo));
        expect([velocidad, velocidadMaxima, estilo, brazadas, vueltas], ruta).toEqual([
          '0.0',
          '0.0',
          '',
          '0',
          '0',
        ]);
      }
    }
  },
);

test(
  'AC-05 El día parcial se distingue en los datos del reloj',
  etiquetasAdversariales('AC-05'),
  () => {
    for (const [indice, grupo] of grupos.entries()) {
      for (const { ruta } of grupo.slice(3)) {
        const dias = porDia(ruta);
        expect([...dias.keys()].sort(), ruta).toEqual(
          fechas(ruta.includes('November') ? '11' : '09', 1, 30),
        );
        for (const [dia, filas] of dias) {
          const parcial = dia === '2019.11.20';
          const horas = filas.map((fila) => fila[1]).sort();
          const detalle = ruta + ' — ' + dia;
          const [minimo, maximo] = [
            [parcial ? 3 : 12, parcial ? 4 : 16],
            [parcial ? 1 : 6, parcial ? 2 : 10],
            [3, 6],
          ][indice];
          expect(filas.length, detalle).toBeGreaterThanOrEqual(minimo);
          expect(filas.length, detalle).toBeLessThanOrEqual(maximo);
          if (indice === 0) {
            expect(
              parcial
                ? horas.at(-1)! < '09:00:00'
                : horas[0] < '02:00:00' && horas.at(-1)! >= '21:00:00',
              detalle,
            ).toBe(true);
          } else if (indice === 1) {
            const pasos = filas.reduce((suma, fila) => suma + Number(fila[2]), 0);
            expect(parcial ? pasos < 100 : pasos >= 600, detalle).toBe(true);
          } else {
            expect(horas.at(-1)! < '08:00:00', detalle).toBe(true);
          }
        }
      }
    }
  },
);

const casos = [
  ['mismo-dato-en-tres-archivos', grupos.flatMap((grupo) => [grupo[0], grupo[2], grupo[3]])],
  ['mes-solo-mensual', grupos.map((grupo) => grupo[4])],
  ['diario-de-sueno-con-tres-dias', [sueno[0]]],
  ['noche-empieza-antes-en-el-semanal', [sueno[1], sueno[5]]],
  ['siesta-de-un-tramo-ligero', [sueno[2], sueno[4]]],
  ['actividad-de-8-o-17-columnas', resumenes],
  ['dia-parcial', grupos.slice(0, 2).flatMap((grupo) => [grupo[1], grupo[3]])],
  ['noche-ausente-del-semanal', [sueno[3], sueno[5]]],
  ['semanal-llega-al-lunes', [sueno[5]]],
  ['velocidad-ausente-escrita-como-cero', resumenes.slice(2)],
] as const;

test(
  'AC-06 La lista de casos guía a los archivos del reloj con su nombre de Drive',
  etiquetasAdversariales('AC-06'),
  () => {
    const catalogo = leerCatalogo();
    expect(Object.keys(catalogo).sort()).toEqual(['archivos', 'casos']);
    expect(catalogo.archivos).toEqual(expect.arrayContaining(archivos));
    expect(catalogo.archivos).toHaveLength(archivos.length);
    expect(catalogo.casos).toHaveLength(casos.length);
    for (const [indice, [id, referencias]] of casos.entries()) {
      const caso = catalogo.casos.find((entrada) => entrada.numero === indice + 1);
      expect(caso, id).toBeDefined();
      expect(caso, id).toEqual({
        numero: indice + 1,
        id,
        archivos: expect.any(Array),
        titulo: expect.stringMatching(/\S/),
        que_mirar: expect.stringMatching(/\S/),
      });
      expect([...caso!.archivos].sort(), id).toEqual(referencias.map(({ ruta }) => ruta).sort());
    }
    expect(leerEjemplo('LEEME.md')).toMatch(/\S/);
    const rutas = archivos.map(({ ruta }) => ruta);
    const carpetas = [...new Set(rutas.map((ruta) => ruta.slice(0, ruta.lastIndexOf('/'))))];
    const arbol = readdirSync(raizEjemplos, { recursive: true, withFileTypes: true });
    const entradas = arbol.map((entrada) => {
      const ruta = entrada.parentPath.slice(raizEjemplos.length + 1).replaceAll('\\', '/');
      const relativa = ruta ? ruta + '/' + entrada.name : entrada.name;
      expect(entrada.isDirectory() || entrada.isFile(), relativa).toBe(true);
      return relativa + (entrada.isDirectory() ? '/' : '');
    });
    expect(entradas.sort()).toEqual(
      [
        'catalogo.json',
        'LEEME.md',
        'health_sync/',
        ...carpetas.map((carpeta) => carpeta + '/'),
        ...rutas,
      ].sort(),
    );
  },
);

test(
  'AC-07 Los ejemplos de datos del reloj son pequeños y sus fechas son de 2019',
  etiquetasAdversariales('AC-07'),
  () => {
    let total = 0;
    for (const { ruta } of archivos) {
      const { filas } = leerCsv(ruta);
      expect(filas.length, ruta).toBeLessThanOrEqual(500);
      const indiceFecha = resumenes.some((entrada) => entrada.ruta === ruta) ? 3 : 0;
      for (const fila of filas) expect(fila[indiceFecha], ruta).toMatch(/^2019\./);
      total += filas.length;
    }
    expect(total).toBeLessThanOrEqual(3000);
    for (const ruta of ['catalogo.json', 'LEEME.md']) {
      const texto = leerEjemplo(ruta);
      expect(texto, ruta).not.toMatch(/(?<!\d)(?!2019)(?:19|20)\d{2}(?!\d)/);
      expect(texto, ruta).not.toMatch(
        /(?<![\d.])[+-]?\d{1,3}\.\d+(?:[^\S\r\n]*[,;][^\S\r\n]*|[^\S\r\n]+)[+-]?\d{1,3}\.\d+(?![\d.])/,
      );
    }
  },
);
