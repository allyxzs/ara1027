# ARA 1027 — Atlas de Suelo

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demostración del Atlas de Suelo](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo del Atlas de Suelo" width="96">

**Cada parcela de tu tierra, mapeada por el suelo que hay debajo.**

ARA 1027 es un atlas edafológico local y privado escrito en Rust solo con
la biblioteca estándar — cero crates externas, sin nube, sin CDN, sin
telemetría. Mapea parcelas de suelo (tipo de suelo, textura, uso de la
tierra, área en hectáreas, posición en la cuadrícula, pH y humedad), las
filtra y calcula estadísticas, todo en tu máquina en `127.0.0.1:10270`.

La interfaz es trilingüe: **inglés por defecto**, con Português y Español
a un toque (selector EN/PT/ES visible, preferencia guardada en
`localStorage`).

![Interfaz del Atlas de Suelo](assets/print.png)

## Qué hace

- **Mapa edafológico (héroe):** parcelas como bloques clicables en una
  cuadrícula, coloreadas por tipo de suelo (Latosol, Argisol, Neosol,
  Gleysol, Cambisol y Planosol en la demo), cada bloque mostrando tipo,
  textura, uso y área.
- **Ficha de la parcela:** haz clic en una parcela para ver su ficha
  completa — tipo de suelo, textura, uso, área, posición en la cuadrícula
  y medidores de pH y humedad.
- **Filtros:** por tipo de suelo, uso de la tierra y textura, aplicados
  por la API JSON local; el mapa conserva las posiciones en la
  cuadrícula, así los huecos quedan honestos.
- **Estadísticas:** área total, número de parcelas, diversidad de tipos
  de suelo, parcela mayor, área por tipo de suelo, área por uso, pH y
  humedad medios ponderados por área.
- **Tus propios datos:** pasa un archivo JSON de parcelas (campos en
  inglés o portugués) a la CLI o a la API. Un parser JSON propio se
  encarga — sin dependencias.
- **Demo y gráfico determinísticos:** datos ilustrativos fijos con fecha
  2026-12-17 y un gráfico SVG generado por el propio agente.

## Demo (salida real)

```console
$ ./bin/ara1027 demo --lang es
{"agent":"ara1027","name":"Soil Atlas","date":"2026-12-17","lang":"es","illustrative":true,"note":"Datos ilustrativos y locales; no sustituye un estudio edafológico oficial.","filters":{"soil_type":null,"land_use":null,"texture":null},"total":12,"area_total_ha":143.1,"parcels":[{"name":"Alto Café","soil_type":"Latosol","texture":"clay","land_use":"coffee","area_ha":18.5,"row":0,"col":0,"ph":5.6,"moisture":62}, …],"stats":{"area_by_type":[{"label":"Latosol","area_ha":53.8,"parcels":3}, …],"largest":{"name":"Chapada Central", … "area_ha":24.6, …},"diversity_types":6, …}}
```

Filtrando el ejemplo incluido solo a parcelas de Latosol:

```console
$ ./bin/ara1027 atlas exemplo/parcelas.json --tipo Latosol
{…"filters":{"soil_type":"latosol",…},"total":3,"area_total_ha":53.8,…}
```

![Área por tipo de suelo](assets/grafico.svg)

## Cómo ejecutar

Requiere toolchain de Rust (`cargo`); no se descarga nada — no hay crates
externas.

```console
./bin/ara1027 serve          # interfaz web en http://127.0.0.1:10270
./bin/ara1027 demo           # demo offline determinística (JSON)
./bin/ara1027 demo --lang es # nota/ayuda de la demo en español (en|pt|es)
./bin/ara1027 atlas exemplo/parcelas.json
./bin/ara1027 atlas exemplo/parcelas.json --tipo Latosol --uso coffee
./bin/ara1027 grafico assets/grafico.svg
./bin/ara1027 --version
make check                   # pruebas + demo + ejemplo + diff del gráfico
```

### Formato del archivo de parcelas

`{"parcels":[…]}` (o un array puro). Las claves en portugués también
funcionan (`nome`, `tipo`, `textura`, `uso`, `linha`, `coluna`,
`umidade`):

```json
{"parcels": [
  {"name": "Alto Café", "soil_type": "Latosol", "texture": "clay",
   "land_use": "coffee", "area_ha": 18.5, "row": 0, "col": 0,
   "ph": 5.6, "moisture": 62}
]}
```

La validación es honesta: área mayor que 0, pH entre 0 y 14, humedad entre
0 y 100, índices de la cuadrícula ≥ 0 y nombre/tipo/textura/uso no vacíos.

## API (solo local, `127.0.0.1:10270`)

| Ruta | Descripción |
|---|---|
| `GET /` | Interfaz web trilingüe (EN por defecto, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1027","porta":10270}` |
| `GET /api/demo` | Atlas de demostración determinístico (JSON) |
| `POST /api/atlas` | Filtros `{"soil_type":"Latosol","land_use":"coffee","texture":"clay"}` sobre la demo, o `{"parcels":[…],"filters":{…}}` con tus datos |

## Pruebas

```console
make test    # cargo test
make check   # pruebas + demo + atlas en el ejemplo + diff byte a byte del grafico.svg
```

La suite cubre el núcleo (filtros, estadísticas, ficha de la parcela,
validación), el parser JSON, los payloads de la API, el gráfico
determinístico, la página trilingüe (diccionarios EN/PT/ES con el mismo
conjunto de claves, selector, `localStorage`, inglés por defecto) y los
tres READMEs enlazándose entre sí.

## Privacidad

Local y privado por diseño: el servidor escucha solo en
`127.0.0.1:10270`, sin nube, sin CDN, sin telemetría y sin crates
externas. Tus archivos de parcelas nunca salen de tu máquina.

## Límites honestos

- Las parcelas incluidas son **datos ilustrativos y locales**, inventados
  para la demo. Este atlas **no sustituye un estudio edafológico
  oficial** — confirma clases de suelo, pH y humedad con muestreo de campo
  y un profesional cualificado antes de decisiones agronómicas.
- El mapa es una cuadrícula de parcelas, no un SIG: sin coordenadas,
  proyecciones ni imágenes de satélite.
- Las clases de suelo de la demo siguen nombres de estilo brasileño
  (Latosol, Argisol, …); otros sistemas de clasificación son solo
  etiquetas que puedes escribir en tu archivo.

## Licencia

MIT © 2026 allyxzs — mira [LICENSE](LICENSE).
