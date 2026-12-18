# ARA 1451 · Rastreador de las Lunas de Júpiter

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Ío, Europa, Ganímedes y Calisto, alineadas en un mismo hilo.

## Qué hace

Galileo vio cuatro estrellas que no se quedaban quietas. Este rastreador propaga las lunas galileanas en sus órbitas casi circulares desde una época de referencia fija y muestra dónde está cada una junto al disco de Júpiter —al este u oeste, en tránsito u oculta tras el planeta— con la extensión aparente de toda la fila.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (determinista, sin conexión)

```console
$ ./bin/ara1451 demo
ARA 1451 · Jupiter Moons Tracker — 4.9 AU
  Io        +0.85 Rj  transit
  Europa    -6.42 Rj  west
  Ganymede  +1.15 Rj  east
  Callisto  +13.03 Rj  east
  transit 1 · occulted 0 · span 6.38 arcmin
```

## Cómo ejecutarlo

Cero dependencias, solo biblioteca estándar. El servidor escucha solo en `127.0.0.1`: nada sale de tu máquina. La interfaz web es trilingüe (EN por defecto, PT, ES) con preferencia de idioma guardada.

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

## Pruebas

`make check` runs the full suite (core math, trilingual UI key parity across EN/PT/ES, README links, server health), regenerates `assets/grafico.svg` and diffs it byte for byte.

## Privacidad

Local por diseño: sin cuentas, sin telemetría, sin peticiones externas, sin CDN. Tus datos nunca salen de esta computadora.

## Límites honestos

Aproximación de órbitas circulares desde una época fija: el patrón y el ritmo son correctos, las posiciones exactas derivan con los meses. Para apuntar el telescopio, consulta una efeméride real.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA de agentes locales y privados.
