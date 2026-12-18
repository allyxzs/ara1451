# ARA 1451 · Jupiter Moons Tracker

[Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Io, Europa, Ganymede and Callisto, lined up on one string.

## What it does

Galileo saw four stars that would not sit still. This tracker propagates the Galilean moons on their near-circular orbits from a fixed reference epoch and shows where each one sits beside Jupiter's disc — east or west, in transit, or hidden behind the planet — with the apparent span of the whole line-up.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (deterministic, offline)

```console
$ ./bin/ara1451 demo
ARA 1451 · Jupiter Moons Tracker — 4.9 AU
  Io        +0.85 Rj  transit
  Europa    -6.42 Rj  west
  Ganymede  +1.15 Rj  east
  Callisto  +13.03 Rj  east
  transit 1 · occulted 0 · span 6.38 arcmin
```

## Run it

Zero dependencies, standard library only. The server binds to `127.0.0.1` only — nothing leaves your machine. The web UI is trilingual (EN default, PT, ES) with a saved language preference.

```bash
./bin/ara1451 demo                 # deterministic offline demo
./bin/ara1451 track exemplo/luas.json
./bin/ara1451 grafico assets/grafico.svg
./bin/ara1451 serve                # http://127.0.0.1:14510
make check                        # tests + chart diff + demo + example
```

## Local API

- `GET /api/health` → `{"ok":true,"agente":"ara1451","porta":14510}`
- `GET /api/demo` → demo result as JSON
- `POST /api/track` → JSON body like `exemplo/luas.json`, result as JSON

## Tests

`make check` runs the full suite (core math, trilingual UI key parity across EN/PT/ES, README links, server health), regenerates `assets/grafico.svg` and diffs it byte for byte.

## Privacy

Local-first by design: no accounts, no telemetry, no external requests, no CDN. Your inputs never leave this computer.

## Honest limits

Circular-orbit approximation from a fixed epoch: the pattern and rhythm are right, exact positions drift over months. For telescope pointing, check a real ephemeris.

## License

MIT © 2026 allyxzs. Part of the ARA family of local, private agents.
