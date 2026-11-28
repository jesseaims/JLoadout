# Piano di sviluppo — Jesse's Loadout

Nome provvisorio. Documento di partenza, 28 novembre 2026. Le informazioni non ancora provate su un PC reale sono segnate **Da verificare**.

## 1. Idea

Un'app desktop per Windows che trova, salva e ripristina le **impostazioni dei giochi**: sensibilità, mirino, keybind, grafica, autoexec e simili.

Problemi che risolve:
- impostazioni perse dopo una formattazione, un cambio di PC o un aggiornamento che le azzera;
- setup diversi da tenere e confrontare (torneo, streaming, PC portatile);
- nessun modo semplice di passare la propria configurazione a un amico o a un altro PC.

Principi, gli stessi di Jesse's Archive:
- **tutto in locale**: niente account, niente server del progetto; la rete serve solo per gli aggiornamenti;
- **nessuna modifica senza un'azione esplicita**: l'app legge le cartelle dei giochi e le modifica solo quando l'utente ripristina, e prima di ogni ripristino salva lo stato attuale;
- **giochi descritti come dati**: ogni gioco è un file in `games/`, così aggiungerne uno non richiede codice e la community può contribuire con una PR;
- **onestà sui limiti**: molti giochi tengono parte delle impostazioni sul proprio server (per esempio Valorant e Overwatch 2); l'app dice chiaramente cosa salva e cosa no.

## 2. Funzionalità

### Prima versione (MVP)
- **Rilevamento** dei giochi installati: cartelle note, registro di Windows, librerie Steam (`libraryfolders.vdf`), Epic e Riot dove possibile.
- **Snapshot**: copia dei file di configurazione di un gioco, con data, nome facoltativo e nota.
- **Ripristino** di uno snapshot:
  - rifiutato se il gioco è in esecuzione;
  - prima salva automaticamente lo stato attuale (snapshot «prima del ripristino»);
  - scrittura atomica file per file, con annullamento se un file fallisce.
- **Confronto** tra due snapshot o con lo stato attuale: elenco dei file cambiati e differenze riga per riga per i file di testo (`.cfg`, `.ini`, `.txt`, `.json`).
- **Esporta/importa** uno snapshot come file unico (`.jloadout`, zip con manifest) per un altro PC o un amico.
- Interfaccia in **italiano e inglese**, poi le altre lingue come in Jesse's Archive.

### Dopo l'MVP
- **Snapshot automatico alla chiusura del gioco**: l'app in area di notifica controlla i processi e salva solo se qualcosa è cambiato.
- **Profili** («Torneo», «Stream», «Portatile»): snapshot con nome da applicare con un clic.
- **Cartella cloud** facoltativa (OneDrive, Google Drive…) per avere gli snapshot su più PC; sperimentale come in Jesse's Archive.
- **Pulizia**: tenere gli ultimi N snapshot automatici e quelli con nome per sempre.
- **Condivisione del mirino** dove il gioco lo permette solo come codice (Valorant, CS2): salvataggio e copia dei codici.
- Aggiornamento automatico firmato, installer Inno Setup, pagina sul sito, annunci su Discord.

### Fuori dall'ambito
- Modificare o generare impostazioni (niente «ottimizzatori» o tweak di sistema).
- Toccare file protetti da anti-cheat o file dei salvataggi di gioco.
- Leggere o copiare file che possono contenere credenziali o token di accesso (vedi §5).

## 3. Giochi iniziali

Percorsi indicativi, **tutti Da verificare** su un PC reale prima di inserirli in `games/`:

| Gioco | Dove sono le impostazioni | Note |
|---|---|---|
| Counter-Strike 2 | `Steam\userdata\<id>\730\local\cfg\` e `…\game\csgo\cfg\autoexec.cfg` nella cartella di installazione | Un profilo per ogni account Steam del PC |
| Minecraft Java | `%APPDATA%\.minecraft\options.txt` (più `optionsof.txt` con OptiFine) | Launcher alternativi con cartelle diverse |
| Fortnite | `%LOCALAPPDATA%\FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini` | Parte delle impostazioni sta sui server di Epic |
| Apex Legends | `%USERPROFILE%\Saved Games\Respawn\Apex\local\` (`settings.cfg`, `videoconfig.txt`) | Steam ed EA App |
| Rainbow Six Siege | `Documents\My Games\Rainbow Six - Siege\<id>\GameSettings.ini` | Una cartella per ogni account |
| Rocket League | `Documents\My Games\Rocket League\TAGame\Config\` | |
| Valorant | `%LOCALAPPDATA%\VALORANT\Saved\Config\…\GameUserSettings.ini` | Solo grafica: mirino, sensibilità e tasti stanno sull'account Riot |
| League of Legends | `<installazione>\Config\` (`game.cfg`, `PersistedSettings.json`) | Parte sincronizzata dal client |

Prima versione, deciso il 28 novembre 2026: **Fortnite, Minecraft Java e Rainbow Six Siege**, i primi giochi su cui provare l'app. Le definizioni sono in `games/` come bozze (`"verified": false`) e diventano supportate dopo il collaudo su PC reale. Poi CS2 e gli altri.

Punti **Da verificare** per i tre giochi:
- Fortnite: quali impostazioni restano davvero in `GameUserSettings.ini` e quali solo sui server di Epic; se esistono altri file locali utili (per esempio `ClientSettings.Sav`).
- Minecraft: `javaw.exe` è il processo di qualsiasi programma Java, quindi il controllo «gioco in esecuzione» va rifinito (per esempio con la riga di comando o la finestra); cartelle di launcher alternativi (Prism, CurseForge, Modrinth).
- Rainbow Six Siege: nome attuale della cartella e del file dopo gli ultimi aggiornamenti, nomi dei processi, cosa contengono le cartelle per account oltre a `GameSettings.ini`.

## 4. Architettura

Stessa base di Jesse's Archive, per riusare esperienza e codice:

| Area | Tecnologia |
|---|---|
| Backend | Rust (rilevamento, copia, confronto, archivio, processi) |
| Desktop | Tauri 2: finestra, area di notifica, singola istanza, aggiornamenti |
| Interfaccia | React 19 + TypeScript + Vite, traduzioni come in Jesse's Archive (`t('…')`, `src/locales/`) |
| Distribuzione | Setup Inno Setup con WebView2, aggiornamento firmato Ed25519, AutoPublish |

### Definizione di un gioco (`games/<id>.json`)
```json
{
  "id": "rainbow-six-siege",
  "name": "Rainbow Six Siege",
  "verified": false,
  "process": ["RainbowSix.exe"],
  "detect": [{ "root": "documents", "path": "My Games/Rainbow Six - Siege" }],
  "files": [
    { "root": "documents", "path": "My Games/Rainbow Six - Siege/{account}", "include": ["GameSettings.ini"] }
  ],
  "exclude": ["*.log"],
  "notes": { "it": "…", "en": "…" }
}
```
- **Radici** consentite, risolte dal backend: `appdata`, `localappdata`, `documents`, `saved_games`, `steam_userdata`, `steam_app:<id>`, `install:<chiave di registro>`. `documents` va risolta con la cartella nota di Windows, non con `%USERPROFILE%\Documents`, perché OneDrive può spostarla (**Da verificare**).
- I percorsi delle definizioni sono **sempre relativi** a una radice, con `/` come separatore: niente `..`, niente percorsi assoluti, niente collegamenti simbolici seguiti fuori dalla radice.
- `{account}`, come segmento intero del percorso, vuol dire «ogni sottocartella è un account» (per esempio Rainbow Six Siege); è l'unico segnaposto ammesso.
- `detect`: il gioco risulta presente se esiste almeno uno dei percorsi indicati. Il rilevamento tramite Steam (`{ "steam_app": 730 }`) arriverà con il primo gioco Steam.
- `include` ed `exclude` contengono nomi di file con `*`, non percorsi. `exclude` è obbligatorio e copre i file vicini che possono contenere credenziali.
- `verified` resta `false` finché i percorsi non sono collaudati su un PC reale; l'interfaccia mostra «Da verificare».
- Il test `tests/games.test.mjs` verifica tutte le definizioni con queste regole (campi, radici, percorsi, esclusi, nessun file noto per contenere credenziali, note in ogni lingua).

### Archivio degli snapshot
- In `%LOCALAPPDATA%\JesseLoadout\snapshots\`, sovrascrivibile con la variabile `JESSE_LOADOUT_DATA` per test e demo.
- File salvati per hash SHA-256 (un file uguale in più snapshot occupa spazio una volta sola) più un manifest JSON per snapshot: gioco, account, data, tipo (manuale, automatico, prima del ripristino), nome, nota, elenco file con hash e dimensioni.
- Scritture atomiche: file temporaneo e poi rinomina, come in Jesse's Archive.

### Flusso del ripristino
1. Il gioco non deve essere in esecuzione.
2. Snapshot automatico dello stato attuale.
3. Verifica degli hash dei file da ripristinare.
4. Scrittura atomica di ogni file; in caso di errore si rimettono i file già scritti dallo snapshot del punto 2.
5. Messaggio finale con i file cambiati.

## 5. Sicurezza e privacy
- L'app legge solo i percorsi delle definizioni; gli **esclusi** sono espliciti nella definizione e coprono i file noti per contenere token o sessioni (per esempio `loginusers.vdf`, `config.vdf` di Steam, file dei client Riot ed Epic).
- Niente cifratura degli snapshot nella prima versione: le impostazioni non sono segrete. Un file esportato mostra prima l'elenco dei file contenuti.
- Un `.jloadout` importato è un input non fidato: dimensione massima, nessun percorso fuori dalla radice, solo giochi conosciuti, anteprima prima del ripristino.
- Nessun contatto con i server dei giochi e nessuna lettura della memoria dei processi: solo il nome dei processi in esecuzione.

## 6. Test
- **Mai le cartelle reali dei giochi nei test**: radici finte in directory temporanee con file sintetici (variabili d'ambiente per ogni radice, come `JESSE_ARCHIVE_VAULT`).
- Test Rust per rilevamento, snapshot, deduplicazione, ripristino con errore a metà, import malevolo (percorsi `..`, archivi enormi).
- Test delle definizioni dei giochi (schema, radici ammesse, esclusi obbligatori).
- Test dell'interfaccia con jsdom come in Jesse's Archive.
- CI GitHub Actions su Windows: `tsc`, formattazione, `cargo test`, test frontend e traduzioni.
- Collaudo manuale su PC reale, gioco per gioco, prima di dichiararlo supportato.

## 7. Tappe

| Tappa | Contenuto | Fatto quando |
|---|---|---|
| M0 · Base | Progetto Tauri, CI, formattazione, traduzioni IT/EN, AGENTS.md | La finestra vuota parte e la CI è verde |
| M1 · Motore | Definizioni, rilevamento Steam e cartelle, snapshot, archivio, ripristino sicuro, test | Snapshot e ripristino funzionano sulle radici finte |
| M2 · Interfaccia | Elenco giochi, snapshot, ripristino, confronto, esporta/importa | Collaudo con Fortnite, Minecraft e Rainbow Six Siege su PC reale |
| M3 · Uscita | Setup, aggiornamento firmato, pagina sul sito, annuncio | Prima versione pubblica (0.1.0) |
| M4 · Comodità | Snapshot alla chiusura del gioco, profili, cartella cloud, altri giochi | Versioni successive |

## 8. Da decidere
- **Nome definitivo** (Jesse's Loadout è provvisorio) e logo.
- Repository GitHub pubblico da subito o alla prima versione.
- Pagina sul sito attuale (`jessearchive.it/loadout/`) o sito separato.
