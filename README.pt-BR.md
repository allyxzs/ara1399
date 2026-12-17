<p align="center"><img src="assets/demo.gif" alt="ARA 1399 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1399 logo" width="120"></p>

# ARA 1399 — Central Suprema Cultura

**O catálogo-galeria dourado da família ARA 13xx — 100 agentes de cultura, memória & futuro, navegáveis por tema e papel.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1399/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1399 é o catálogo e hub da família ARA 13xx (cultura, memória & futuro). Ele embute nomes e descrições exatos de ara1300–ara1399, conta agentes por tema (21) e por papel (Curador, Guia, Arquivo, Explorador, Ateliê, Central Suprema) e permite buscar/filtrar por tema, papel, nome, descrição ou número — sem diferenciar acentos — com link para cada repositório no GitHub (só links; o servidor não faz chamadas de rede).

- Galeria dourada sobre preto com placas de exposição emolduradas e pílulas de filtro por tema e papel
- Busca por termo, tema, papel ou número (tente `museus`, `poesia`, `1399`)
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, grafico.svg gerado pelo próprio código

## Interface

![ARA 1399](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1399 demo
./bin/ara1399 catalog museus
./bin/ara1399 search exemplo/busca.json
./bin/ara1399 grafico assets/grafico.svg
./bin/ara1399 serve   # http://127.0.0.1:13990
make check
```

## Demo determinística (trecho)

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

## Exemplo de entrada

Veja [`exemplo/busca.json`](exemplo/busca.json) — busca fixa por `museus`, totalmente offline. Os dados do catálogo estão embutidos em `src/catalogo.rs`.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1399","porta":13990}` |
| GET | `/api/demo` | catálogo completo + contagens por tema/papel |
| GET | `/api/catalog?q=&theme=&role=` | busca/filtro por termo, tema e papel |
| POST | `/api/search` | busca `{"query":"museus","theme":"","role":""}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1:13990`, offline, sem telemetria, sem CDN e sem nuvem. Os únicos links de saída são os dos repositórios no GitHub que você clicar. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Este hub é um retrato embutido e offline do catálogo ara1300–ara1399. Ele não confere se um repositório está online, renomeado ou atualizado, e nomes/descrições aparecem exatamente como definidos para a família, em português (rótulos de papel traduzidos só para exibição).

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
