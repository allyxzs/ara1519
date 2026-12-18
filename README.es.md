<p align="center"><img src="assets/demo.gif" alt="ARA 1519 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1519 logo" width="120"></p>

# ARA 1519 — Digital Evidence Log

**Encadena cada captura y archivo con SHA-256 para que la alteración se note.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1519/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1519 arma un registro de evidencias encadenado por hash: el contenido de cada ítem se resume con SHA-256 (implementado desde cero, sin crates) y se encadena al anterior, de modo que editar, quitar o reordenar ítems rompe la cadena y la verificación señala el primer eslabón roto.

- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión
- Gráfico SVG generado por el propio código (diff byte a byte en `make check`)
- Cero dependencias, solo biblioteca estándar
- UI: evidence chain links (accent #94a3b8), dark glass dashboard

## Interfaz

![ARA 1519](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1519 demo
./bin/ara1519 verify exemplo/evidence.json
./bin/ara1519 grafico assets/grafico.svg
./bin/ara1519 serve   # http://127.0.0.1:15190
make check
```

## Demo determinista (salida real)

```text
{
  "agent": "ara1519",
  "broken_at": null,
  "chain_valid": true,
  "chart": [
    {
      "label": "Screenshot checkout",
      "value": 31
    },
    {
      "label": "Receipt email",
      "value": 30
    },
    {
      "label": "Chat export",
      "value": 23
    }
  ],
  "disclaimer": "Educational integrity log only — not legal advice, not a notary, not proof of authenticity or time in court.",
  "entries": [
    {
      "captured_at": "2026-12-18T10:00:00",
      "chain_hash": "c406b00339428a689b58d9c3f1a88a9bf526c074ccbfcac6cc6013bebdf83ca2",
      "content_bytes": 31,
      "content_hash": "7b2d97d9112cc040be5ae18aff0a906fbd19b06740dc10f32d554dbeadc9a2c0",
      "index": 0,
      "label": "Screenshot checkout",
      "prev_hash": "0000000000000000000000000000000000000000000000000000000000000000",
      "source": "phone",
      "verified": true
    },
    {
      "captured_at": "2026-12-18T10:05:00",
      "chain_hash": "34dc0231da760c3be5e362f71b2cbd8079f97a7f7545971b1b03c58978726067",
      "content_bytes": 30,
      "content_hash": "7cad82593eb76bddbe02e8268289dc31a4014e6fd3da272cc721354ff67fbe3b",
      "index": 1,
      "label": "Receipt email",
      "prev_hash": "c406b00339428a689b58d9c3f1a88a9bf526c074ccbfcac6cc6013bebdf83ca2",
      "source": "mailbox",
      "verified": true
    },
    {
      "captured_at": "2026-12-18T10:10:00",
      "chain_hash": "d7f02e5b193ac5db6298e3b55035e5eb812cf09e0e99872357aa138088284b75",
      "content_bytes": 23,
…
```

## Ejemplo de entrada

[`exemplo/evidence.json`](exemplo/evidence.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

```json
{
  "entries": [
    {
      "label": "Screenshot checkout",
      "content": "checkout-page-bytes-example-001",
      "captured_at": "2026-12-18T10:00:00",
      "source": "phone"
    },
    {
      "label": "Receipt email",
      "content": "receipt-email-text-example-002",
      "captured_at": "2026-12-18T10:05:00",
      "source": "mailbox"
    },
    {
      "label": "Chat export",
      "content": "chat-export-example-003",
      "captured_at": "2026-12-18T10:10:00",
      "source": "chat app"
    }
  ]
}
```

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1519","porta":15190}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/verify` | main analysis (JSON body like the example) |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1:15190`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos — lee esto

Solo un registro educativo de integridad: no es asesoramiento legal, no es notaría ni prueba autenticidad, autoría u hora ante un tribunal. La cadena de hash solo muestra si este registro cambió tras el resumen; conserva los originales, usa sello de tiempo confiable/notaría y busca un profesional calificado para uso legal.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
