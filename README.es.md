<p align="center"><img src="assets/demo.gif" alt="ARA 1827 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1827 logo" width="120"></p>

# ARA 1827 — Planificador de Transporte de Esquí

**Traslados a la estación, pases de remonte y equipo — con precio antes de la primera góndola.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1827/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1827 planifica la logística de un viaje de esquí: pone precio al traslado de ida y vuelta (shuttle, tren o taxi), aplica descuentos de pase y alquiler de equipo por varios días, estima el peso del equipo que llevas y calcula cuánto esquí deja realmente el día de llegada.

- Interfaz de línea de góndola, con cabina que se mueve según los días de esquí
- Desglose de traslado, pase y equipo con descuentos por días
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión

## Interfaz

![ARA 1827](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1827 demo
./bin/ara1827 plan exemplo/ski.json
./bin/ara1827 grafico assets/grafico.svg
./bin/ara1827 serve   # http://127.0.0.1:18270
make check
```

## Demo determinista

```text
ARA 1827 — Ski Trip Transport Planner (demo, 2026-12-18)
2 people · 4 ski days · 85 km shuttle transfer · arrival 9h
transfer 61.20 · lift passes 446.40 · gear 201.60
total 709.20 · per person/day 88.65 · ski hours 28.0 · pass discount 10%
```

## Entrada de ejemplo

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1827","porta":18270}` |
| GET | `/api/demo` | Resultado de la demo determinista |
| POST | `/api/plan` | Calcular desde JSON |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Los precios, tarifas y descuentos son cifras ilustrativas de planificación que tú introduces — cada estación fija sus precios de pase, alquiler y traslado, y el tiempo puede cerrar remontes. Esto **no** sustituye a la estación, al transportista ni a los boletines oficiales de avalanchas y tiempo; consúltalos antes de viajar.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
