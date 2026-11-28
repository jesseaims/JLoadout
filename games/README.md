# Definizioni dei giochi

Un file `<id>.json` per ogni gioco supportato: dove sono le impostazioni, quali file salvare e quali escludere. Il formato e le regole sono descritti in [docs/PLAN.md](../docs/PLAN.md#4-architettura) e controllati da `npm run test:games`.

| File | Gioco | Stato |
|---|---|---|
| `fortnite.json` | Fortnite | Verificato (28 novembre 2026) |
| `minecraft-java.json` | Minecraft Java Edition | Verificato (28 novembre 2026) |
| `rainbow-six-siege.json` | Rainbow Six Siege | Verificato (28 novembre 2026) |

Un gioco diventa supportato (`"verified": true`) solo dopo il collaudo dei percorsi su un PC reale, con l'autorizzazione dell'utente.

I giochi che l'utente aggiunge dall'app non stanno qui: sono salvati nella sua cartella dei dati (`<dati>/games/`), vedi «Giochi aggiunti dall'utente» in [docs/PLAN.md](../docs/PLAN.md).
