<p align="center"><img src="assets/demo.gif" alt="ARA 1827 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1827 logo" width="120"></p>

# ARA 1827 — Planejador de Transporte para Esqui

**Transfer até a estação, passe de teleférico e equipamento — precificados antes da primeira gôndola.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1827/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1827 planeja a logística de uma viagem de esqui: precifica o transfer de ida e volta (shuttle, trem ou táxi), aplica descontos de passe e aluguel de equipamento por vários dias, estima o peso do equipamento que você carrega e calcula quanto esqui o dia da chegada realmente deixa.

- Interface em linha de gôndola, com cabine que se move pelos dias de esqui
- Detalhamento de transfer, passe e equipamento com descontos por dias
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline

## Interface

![ARA 1827](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1827 demo
./bin/ara1827 plan exemplo/ski.json
./bin/ara1827 grafico assets/grafico.svg
./bin/ara1827 serve   # http://127.0.0.1:18270
make check
```

## Demo determinística

```text
ARA 1827 — Ski Trip Transport Planner (demo, 2026-12-18)
2 people · 4 ski days · 85 km shuttle transfer · arrival 9h
transfer 61.20 · lift passes 446.40 · gear 201.60
total 709.20 · per person/day 88.65 · ski hours 28.0 · pass discount 10%
```

## Entrada de exemplo

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1827","porta":18270}` |
| GET | `/api/demo` | Resultado da demo determinística |
| POST | `/api/plan` | Calcular a partir de JSON |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Preços, tarifas e descontos são valores ilustrativos de planejamento que você digita — cada estação define seus preços de passe, aluguel e transfer, e o tempo pode fechar teleféricos. Isto **não** substitui a estação, a transportadora nem os boletins oficiais de avalanche e tempo; confira-os antes de viajar.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
