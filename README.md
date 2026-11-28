# Jesse's Loadout

*Nome provvisorio.* App desktop per Windows che salva e ripristina le impostazioni dei giochi (sensibilità, mirino, keybind, grafica, autoexec): tutto in locale, senza account.

**Stato:** tappa M0. La finestra parte (italiano e inglese) e mostra i giochi previsti; rilevamento, snapshot e ripristino arrivano con la tappa M1. Il piano è in [docs/PLAN.md](docs/PLAN.md).

Primi giochi: Fortnite, Minecraft Java e Rainbow Six Siege, ancora **Da verificare** su un PC reale ([games/](games/)).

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

`JESSE_LOADOUT_DATA` sposta la cartella dei dati (predefinita `%LOCALAPPDATA%\JesseLoadout`), per test e demo.

Licenza: [GPL-3.0-or-later](LICENSE).
