<p align="center"><img src="assets/demo.gif" alt="ARA 1399 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1399 logo" width="120"></p>

# ARA 1399 — Central Suprema Cultura

**El catálogo-galería dorado de la familia ARA 13xx — 100 agentes de cultura, memoria y futuro, navegables por tema y rol.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1399/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1399 es el catálogo y centro de la familia ARA 13xx (cultura, memoria y futuro). Integra los nombres y descripciones exactos de ara1300–ara1399, cuenta agentes por tema (21) y por rol (Curador, Guía, Archivo, Explorador, Taller, Central Suprema) y permite buscar/filtrar por tema, rol, nombre, descripción o número — sin distinguir acentos — con enlace a cada repositorio en GitHub (solo enlaces; el servidor no hace llamadas de red).

- Galería dorada sobre negro con placas de exposición enmarcadas y píldoras de filtro por tema y rol
- Búsqueda por término, tema, rol o número (prueba `museus`, `poesia`, `1399`)
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo sin conexión determinista, grafico.svg generado por el propio código

## Interfaz

![ARA 1399](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1399 demo
./bin/ara1399 catalog museus
./bin/ara1399 search exemplo/busca.json
./bin/ara1399 grafico assets/grafico.svg
./bin/ara1399 serve   # http://127.0.0.1:13990
make check
```

## Demo determinista (extracto)

```text
ARA 1399 — Supreme Culture Hub (demo, 2026-12-17)
- ara1300 Curador de História Local                  [História Local · Curador] https://github.com/allyxzs/ara1300
- ara1301 Guia de História Local                     [História Local · Guia] https://github.com/allyxzs/ara1301
- ara1302 Arquivo de História Local                  [História Local · Arquivo] https://github.com/allyxzs/ara1302
…
- ara1398 Explorador de Memória da Internet          [Memória da Internet · Explorador] https://github.com/allyxzs/ara1398
- ara1399 Central Suprema Cultura                    [Central / Hub · Central Suprema] https://github.com/allyxzs/ara1399
100 agents · 21 themes · 6 roles · showing 100 (query "", theme "", role "")
  História Local 5 · Patrimônio Cultural 5 · Museus 5 · … · Memória da Internet 4 · Central / Hub 1
  role Curador 20 · Guia 20 · Arquivo 20 · Explorador 20 · Ateliê 19 · Central Suprema 1
```

## Ejemplo de entrada

Consulta [`exemplo/busca.json`](exemplo/busca.json) — búsqueda fija de `museus`, totalmente sin conexión. Los datos del catálogo están integrados en `src/catalogo.rs`.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1399","porta":13990}` |
| GET | `/api/demo` | catálogo completo + conteos por tema/rol |
| GET | `/api/catalog?q=&theme=&role=` | búsqueda/filtro por término, tema y rol |
| POST | `/api/search` | búsqueda `{"query":"museus","theme":"","role":""}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Se ejecuta solo en `127.0.0.1:13990`, sin conexión, sin telemetría, sin CDN y sin nube. Los únicos enlaces salientes son los de los repositorios de GitHub en los que haces clic. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Este centro es una instantánea integrada y sin conexión del catálogo ara1300–ara1399. No comprueba si un repositorio está en línea, renombrado o actualizado, y los nombres/descripciones se muestran tal como se definieron para la familia, en portugués (etiquetas de rol traducidas solo para mostrarlas).

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
