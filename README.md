# JLoadout

App desktop per Windows che salva e ripristina le impostazioni dei giochi (sensibilità, mirino, keybind, grafica, autoexec): tutto in locale, senza account.

**Stato:** tappa M2. Per ogni gioco salvi le impostazioni come **preset** con un nome, li rinomini, li elimini e passi da uno all'altro con **Applica** (un clic, con «Annulla» subito dopo). L'app rifiuta se il gioco è aperto, salva sempre lo stato di prima e annulla tutto se una scrittura fallisce. Puoi **aggiungere altri giochi**: quando ne apri uno che JLoadout non conosce, compare in «Aperti adesso» con la cartella delle impostazioni già proposta, ed **esportare** i preset in un file `.jloadout` da importare su un altro PC trascinandolo sulla finestra. Il piano è in [docs/PLAN.md](docs/PLAN.md).

Primi giochi: Fortnite e Minecraft Java (collaudati su un PC reale) e Rainbow Six Siege (ancora **Da verificare**), vedi [games/](games/).

## Sviluppo

Servono Node 24 e Rust stabile.

```powershell
npm install
npm run tauri dev          # app con ricaricamento automatico
npm run format:check       # Prettier + rustfmt
npx tsc --noEmit
cargo test --manifest-path src-tauri/Cargo.toml
npm run test:i18n          # traduzioni complete
npm run test:games         # definizioni dei giochi
```

`JLOADOUT_DATA` sposta la cartella dei dati (predefinita `%LOCALAPPDATA%\JLoadout`). `JLOADOUT_ROOT_APPDATA`, `JLOADOUT_ROOT_LOCALAPPDATA`, `JLOADOUT_ROOT_DOCUMENTS` e `JLOADOUT_ROOT_SAVED_GAMES` spostano le cartelle in cui l'app cerca i giochi: usarle per provare l'app su cartelle finte, mai sulle cartelle reali dei giochi senza volerlo.

Licenza: [GPL-3.0-or-later](LICENSE).
