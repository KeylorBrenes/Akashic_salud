-- El campo identifica la medida. Cada cifra de una actividad tiene su fila y fecha de origen.
CREATE TABLE lecturas (
    dispositivo text NOT NULL,
    campo text NOT NULL CHECK (campo IN (
        'pulso', 'oxigeno', 'pasos', 'actividad', 'actividad_distancia', 'actividad_calorias',
        'actividad_pasos', 'actividad_pulso_promedio', 'actividad_pulso_maximo'
    )),
    momento timestamptz NOT NULL,
    desfase_s integer NOT NULL,
    fin timestamptz CHECK (fin > momento),
    fin_desfase_s integer,
    valor double precision,
    tipo text CHECK (tipo IN ('caminata', 'carrera', 'ciclismo', 'otra')),
    via text NOT NULL,
    archivo text NOT NULL,
    fecha_archivo timestamptz NOT NULL,
    PRIMARY KEY (dispositivo, campo, momento),
    CHECK ((fin IS NULL) = (fin_desfase_s IS NULL)),
    CHECK (CASE campo
        WHEN 'pasos' THEN fin IS NOT NULL AND valor IS NOT NULL AND tipo IS NULL
        WHEN 'actividad' THEN fin IS NOT NULL AND valor IS NULL AND tipo IS NOT NULL
        ELSE fin IS NULL AND valor IS NOT NULL AND tipo IS NULL
    END)
);

CREATE INDEX lecturas_campo_momento ON lecturas (campo, momento);
