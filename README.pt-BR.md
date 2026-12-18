<p align="center"><img src="assets/demo.gif" alt="ARA 1519 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1519 logo" width="120"></p>

# ARA 1519 — Digital Evidence Log

**Encadeie cada print e arquivo com SHA-256 para a adulteração aparecer.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1519/actions/workflows/ci.yml/badge.svg)

## O que faz

ARA 1519 monta um registro de evidências encadeado por hash: o conteúdo de cada item é resumido com SHA-256 (implementado do zero, sem crates) e encadeado ao item anterior, de modo que editar, remover ou reordenar itens quebra a cadeia e a verificação aponta o primeiro elo quebrado.

- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline
- Gráfico SVG gerado pelo próprio código (diff byte a byte no `make check`)
- Zero dependências, só biblioteca padrão
- UI: evidence chain links (accent #94a3b8), dark glass dashboard

## Interface

![ARA 1519](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1519 demo
./bin/ara1519 verify exemplo/evidence.json
./bin/ara1519 grafico assets/grafico.svg
./bin/ara1519 serve   # http://127.0.0.1:15190
make check
```

## Demo determinística (saída real)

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

## Exemplo de entrada

[`exemplo/evidence.json`](exemplo/evidence.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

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

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1:15190`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos — leia isto

Apenas registro educacional de integridade — não é aconselhamento jurídico, não é cartório e não prova autenticidade, autoria ou horário em juízo. A cadeia de hash só mostra se este registro mudou depois do resumo; preserve os originais, use carimbo de tempo confiável/cartório e procure um profissional qualificado para uso jurídico.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
