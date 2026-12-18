# ARA 1451 · Rastreador das Luas de Júpiter

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Io, Europa, Ganimedes e Calisto, enfileiradas num mesmo fio.

## O que faz

Galileu viu quatro estrelas que não ficavam paradas. Este rastreador propaga as luas galileanas em suas órbitas quase circulares a partir de uma época de referência fixa e mostra onde cada uma está ao lado do disco de Júpiter — a leste ou oeste, em trânsito ou escondida atrás do planeta — com a extensão aparente de toda a fila.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (determinística, offline)

```console
$ ./bin/ara1451 demo
ARA 1451 · Jupiter Moons Tracker — 4.9 AU
  Io        +0.85 Rj  transit
  Europa    -6.42 Rj  west
  Ganymede  +1.15 Rj  east
  Callisto  +13.03 Rj  east
  transit 1 · occulted 0 · span 6.38 arcmin
```

## Como rodar

Zero dependências, só biblioteca padrão. O servidor escuta só em `127.0.0.1` — nada sai da sua máquina. A interface web é trilíngue (EN padrão, PT, ES) com preferência de idioma salva.

```bash
./bin/ara1451 demo                 # deterministic offline demo
./bin/ara1451 track exemplo/luas.json
./bin/ara1451 grafico assets/grafico.svg
./bin/ara1451 serve                # http://127.0.0.1:14510
make check                        # tests + chart diff + demo + example
```

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1451","porta":14510}`
- `GET /api/demo` → demo result as JSON
- `POST /api/track` → JSON body like `exemplo/luas.json`, result as JSON

## Testes

`make check` runs the full suite (core math, trilingual UI key parity across EN/PT/ES, README links, server health), regenerates `assets/grafico.svg` and diffs it byte for byte.

## Privacidade

Local por desenho: sem contas, sem telemetria, sem requisições externas, sem CDN. Suas entradas nunca saem deste computador.

## Limites honestos

Aproximação de órbitas circulares a partir de uma época fixa: o padrão e o ritmo estão certos, as posições exatas derivam ao longo dos meses. Para apontar o telescópio, confira uma efeméride real.

## Licença

MIT © 2026 allyxzs. Parte da família ARA de agentes locais e privados.
