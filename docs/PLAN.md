# Piano di sviluppo — JLoadout

Documento di partenza, 28 novembre 2026. Le informazioni non ancora provate su un PC reale sono segnate **Da verificare**.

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
- **Preset** (snapshot con nome): copia dei file di configurazione di un gioco, con data e nome; senza nome diventa «Preset 1», «Preset 2»…; rinominabile ed eliminabile.
- **Giochi aggiunti dall'utente**: nome, cartella delle impostazioni (scelta con la finestra di Windows), tipi di file facoltativi e programma del gioco facoltativo (vedi «Giochi aggiunti dall'utente» in §4). Un gioco aperto che JLoadout non conosce viene proposto in «Aperti adesso», con nome, programma e cartelle probabili già pronti; non viene mai aggiunto senza conferma.
- **Applica** un preset con un clic (ripristino):
  - rifiutato se il gioco è in esecuzione;
  - prima salva automaticamente lo stato attuale (copia automatica «prima del ripristino», tenute le ultime cinque);
  - scrittura atomica file per file, con annullamento se un file fallisce;
  - il messaggio finale offre «Annulla», che rimette le impostazioni di prima e toglie la copia automatica;
  - il preset uguale ai file sul disco è segnato «In uso».
- **Confronto** tra due snapshot o con lo stato attuale: elenco dei file cambiati e differenze riga per riga per i file di testo (`.cfg`, `.ini`, `.txt`, `.json`).
- **Esporta/importa** uno o tutti i preset di un gioco come file unico `.jloadout` per un altro PC o un amico; si importa trascinando il file sulla finestra o con «Importa preset» (vedi «Trasferimento tra PC» in §4).
- Interfaccia in **italiano e inglese**, poi le altre lingue come in Jesse's Archive.

### Dopo l'MVP
- **Snapshot automatico alla chiusura del gioco**: l'app in area di notifica controlla i processi e salva solo se qualcosa è cambiato.
- **Cartella cloud** facoltativa (OneDrive, Google Drive…) per avere gli snapshot su più PC; sperimentale come in Jesse's Archive.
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
| Minecraft Java | `%APPDATA%\.minecraft\options.txt` (più `optionsof.txt` con OptiFine); launcher Horizon: `%APPDATA%\horizon\instances\<istanza>\options.txt` | Launcher alternativi con cartelle diverse |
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

Controllo dei percorsi sul PC dell'utente, 28 novembre 2026, in sola lettura (nomi dei file, nessun contenuto letto): il motore trova tutti e tre i giochi con le definizioni attuali.
- Fortnite: `WindowsClient\GameUserSettings.ini` c'è (1 file). In `Saved\Config` c'è anche `ClientSettings.Sav`, non incluso.
  Collaudo completo, stesso giorno: snapshot salvato; nel gioco distanza visiva da Epic a bassa e mesh da alta a bassa; ripristino (file identico allo snapshot); riaperto il gioco, le due opzioni erano di nuovo Epic e alta e Fortnite non ha sovrascritto il file con il cloud. Processi visti: `FortniteClient-Win64-Shipping.exe` (quello della definizione, riconosciuto da JLoadout), più `FortniteClient-Win64-Shipping_EAC_EOS`, `FortniteLauncher`, `FortniteBootstrapper`, `EasyAntiCheat_EOS`, `EpicGamesLauncher`. Fortnite ora è `"verified": true`.
- Minecraft: `options.txt`, `optionsof.txt`, `optionsshaders.txt` (3 file). Ci sono anche `optionsLC.txt` (Lunar Client), le cartelle `feather` (Feather Client) e `config` (impostazioni dei mod Fabric), non inclusi. L'utente gioca con il launcher Horizon (scritto in Rust): ogni istanza ha la sua cartella in `%APPDATA%\horizon\instances` con il proprio `options.txt`, ora incluso con `{account}` (4 istanze, 4 file). `%APPDATA%\horizon-launcher\accounts.json` contiene i dati di accesso e resta fuori.
  Collaudo completo, stesso giorno, con il launcher Horizon (istanza `hypixel`): snapshot salvato (7 file); nel gioco FOV da 90 a 65 e distanza di rendering da 16 a 2, e l'unico file cambiato è stato l'`options.txt` di quell'istanza; ripristino (file identico allo snapshot, gli altri 6 non toccati); riaperto il gioco, FOV 90 e 16 chunk, e alla chiusura il file era ancora quello ripristinato. Horizon avvia il gioco con `javaw.exe` (Java Adoptium), quello della definizione, riconosciuto da JLoadout. Minecraft ora è `"verified": true`; resta il limite noto: `javaw.exe` è il processo di qualsiasi programma Java.
- Rainbow Six Siege: 18 file. 15 cartelle con nome UUID (account), più 3 cartelle `Throwback_*` delle modalità evento, ognuna con il suo `GameSettings.ini`: `{account}` le prende tutte. La cartella `Benchmark` non ha `GameSettings.ini` e resta fuori.
  Collaudo completo, stesso giorno: snapshot salvato (18 file) con il gioco aperto; nel gioco FOV da 90 a 84 e qualità LOD da Molto alta a Ultra+, e l'unico file cambiato è stato il `GameSettings.ini` dell'account in uso; ripristino a gioco chiuso (1 file cambiato, gli altri 17 non toccati, file identico allo snapshot); riaperto il gioco, FOV 90 e LOD Molto alta, e alla chiusura il file era ancora quello ripristinato (niente sovrascrittura dal cloud di Ubisoft). Processi visti: `RainbowSix_BE.exe` (BattlEye, avvia il gioco) e poi `RainbowSix.exe`, entrambi nella definizione; nel passaggio dall'uno all'altro per un attimo nessuno dei due è in esecuzione. Gioco installato con Ubisoft Connect in `Ubisoft Game Launcher\games\Tom Clancy's Rainbow Six Siege X`. Rainbow Six Siege ora è `"verified": true`.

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
- `{account}`, come segmento intero del percorso, vuol dire «ogni sottocartella è un account» (per esempio Rainbow Six Siege) o un'istanza (per esempio il launcher Horizon di Minecraft); è l'unico segnaposto ammesso.
- `detect`: il gioco risulta presente se esiste almeno uno dei percorsi indicati. Il rilevamento tramite Steam (`{ "steam_app": 730 }`) arriverà con il primo gioco Steam.
- `include` ed `exclude` contengono nomi di file con `*`, non percorsi. `exclude` è obbligatorio e copre i file vicini che possono contenere credenziali.
- `verified` resta `false` finché i percorsi non sono collaudati su un PC reale; l'interfaccia mostra «Da verificare».
- Il test `tests/games.test.mjs` verifica tutte le definizioni con queste regole (campi, radici, percorsi, esclusi, nessun file noto per contenere credenziali, note in ogni lingua).

### Archivio degli snapshot
- In `%LOCALAPPDATA%\JLoadout\snapshots\`, sovrascrivibile con la variabile `JLOADOUT_DATA` per test e demo.
- Contenuti in `objects/<2 caratteri>/<sha256>`: un file uguale in più snapshot occupa spazio una volta sola, e alla lettura l'hash viene ricontrollato.
- Un manifest per snapshot in `manifests/<gioco>/<id>.json`: formato, id, gioco, data (millisecondi), tipo (`manual` o `before_restore`), nome, nota, elenco file con radice, percorso relativo (con la cartella reale dell'account), hash e dimensione. Il tipo «automatico» arriverà con lo snapshot alla chiusura del gioco (M4).
- Uno snapshot copre tutti i file del gioco, anche di più account. I file oltre 16 MiB vengono ignorati: non sono impostazioni.
- Eliminando uno snapshot si cancellano i contenuti che nessun altro manifest usa; se un manifest non è leggibile non si cancella niente.
- Scritture atomiche: file temporaneo nella stessa cartella, scritto su disco, poi rinomina. Operazioni di salvataggio, ripristino ed eliminazione una alla volta.
- Le radici si possono spostare con `JLOADOUT_ROOT_<NOME>` (`JLOADOUT_ROOT_APPDATA`, `…_LOCALAPPDATA`, `…_DOCUMENTS`, `…_SAVED_GAMES`), per provare l'app su cartelle finte.

### Giochi aggiunti dall'utente
- Un file `<dati>/games/custom-<nome>.json` per gioco: nome, cartella assoluta delle impostazioni, modelli dei file (tutti se vuoto), programma facoltativo.
- Diventa una definizione normale con la radice `custom` (la cartella che contiene quella scelta): stesse regole per scansione, preset, applicazione ed esportazione.
- Si copiano solo i file direttamente nella cartella, fino a 500, e sono sempre esclusi i nomi che fanno pensare a credenziali (`*token*`, `*password*`, `*login*`, `*auth*`, `*cookie*`, `*secret*`, `*credential*`, `loginusers.vdf`, `config.vdf`), i programmi (`*.exe`, `*.dll`) e i file temporanei o di log.
- Senza programma indicato JLoadout non può sapere se il gioco è aperto: l'interfaccia lo spiega quando lo si aggiunge.
- Rimuovere il gioco cancella la sua definizione e i suoi preset, non i file del gioco.

### Giochi aperti non ancora conosciuti
- Ogni 4 secondi, con la finestra visibile, JLoadout legge il percorso dei programmi in esecuzione (solo il percorso dell'eseguibile: mai la riga di comando né la memoria).
- Un programma è un gioco se sta in una libreria: `steamapps\common\<gioco>`, `Epic Games\<gioco>`, `EA Games`, `Origin Games`, `Ubisoft Game Launcher\games`, `GOG Galaxy\Games`, `GOG Games`, `XboxGames`, `Riot Games`. Sono esclusi i launcher e gli strumenti (Launcher, Epic Online Services, Riot Client, Steamworks Shared…), i programmi di crash, anti-cheat, installazione e overlay, e i giochi già nel catalogo.
- Il gioco compare in «Aperti adesso» nella barra laterale, senza aprire nulla e senza prendere il focus. Con un clic si apre «Aggiungi gioco» con nome e programma compilati.
- Le cartelle proposte si cercano per nome (del gioco e del programma, ignorando spazi e simboli) in `Documenti\My Games`, `Documenti\<editore>\<gioco>`, `AppData\Local`, `AppData\Roaming`, `AppData\LocalLow\<editore>\<gioco>` e `Saved Games`, fino a quattro livelli sotto; per ultima la cartella di installazione, dove contano solo `.ini` e `.cfg`. Si leggono solo nomi, dimensioni e date dei file, mai i contenuti.
- Prima le cartelle che si chiamano come il gioco e quelle di configurazione (`Config`, `Settings`, `Windows*` di Unreal), poi le più modificate di recente. Sono saltate cache, log, crash, backup, replay, traduzioni, anti-cheat e mod loader. La più probabile è già scelta.
- Se la cartella contiene anche altri file, vengono proposti solo i tipi di impostazioni trovati (per esempio `*.ini, *.cfg`).
- «Non è un gioco, ignora» nasconde quel programma su questo PC.
- Provato sul PC reale con Elden Ring (Steam): proposto mentre era aperto, con la sua cartella delle impostazioni.
- **Da verificare**: i giochi installati fuori da una libreria riconosciuta (Battle.net, cartelle scelte a mano) non vengono proposti; i giochi Unity che salvano le impostazioni nel registro non hanno una cartella da proporre.

### Trasferimento tra PC
- Un `.jloadout` è un documento JSON (formato 1): gioco (id, nome e, per i giochi aggiunti, ciò che l'utente aveva scelto), preset con nome, data e file; ogni file ha radice, percorso, dimensione, sha256 e contenuto in base64.
- All'importazione è un input non fidato: al massimo 64 MiB e 200 preset, ogni file deve essere previsto dalla definizione del gioco, sotto i 16 MiB e con l'hash giusto; altrimenti niente viene importato. Un preset già presente con lo stesso nome e gli stessi contenuti viene saltato.
- I preset importati si aggiungono all'elenco: niente viene applicato finché l'utente non preme «Applica».
- Un gioco aggiunto dall'utente viene aggiunto anche sull'altro PC se la sua cartella esiste allo stesso percorso; altrimenti l'utente lo aggiunge scegliendo la cartella e importa di nuovo. Se la cartella ha un altro nome, i percorsi vengono adattati.
- **Da verificare**: i giochi con una cartella per account (Rainbow Six Siege, istanze di Horizon) tengono i nomi delle cartelle del PC di origine; su un PC con account o istanze diversi il preset scrive in una cartella nuova. Serve una scelta della cartella di destinazione all'applicazione.
- Il file da esportare e quello da importare si scelgono con le finestre di Windows (crate `rfd`, come in Jesse's Archive); il trascinamento usa l'evento di Tauri.

### Flusso del ripristino
1. Il gioco non deve essere in esecuzione (nomi dei processi della definizione).
2. Controllo di ogni file dello snapshot prima di scrivere: deve essere previsto dalla definizione del gioco, il percorso non deve passare da collegamenti simbolici o junction, il contenuto deve corrispondere all'hash.
3. Se nessun file cambierebbe, il ripristino finisce qui, senza scrivere né creare snapshot. Altrimenti snapshot «prima del ripristino» dello stato attuale, se c'è almeno un file.
4. Scrittura atomica dei file cambiati; se una scrittura fallisce, i file già scritti tornano al contenuto precedente (o vengono rimossi se prima non c'erano).
5. Messaggio finale con il numero di file cambiati. I file presenti sul disco ma non nello snapshot restano come sono.

## 5. Sicurezza e privacy
- L'app legge solo i percorsi delle definizioni; gli **esclusi** sono espliciti nella definizione e coprono i file noti per contenere token o sessioni (per esempio `loginusers.vdf`, `config.vdf` di Steam, file dei client Riot ed Epic).
- Niente cifratura degli snapshot né dei `.jloadout`: le impostazioni non sono segrete. L'elenco dei file di ogni preset è visibile nell'interfaccia prima di applicarlo.
- Un `.jloadout` importato è un input non fidato: limiti di dimensione, nessun percorso fuori da quelli della definizione, hash ricontrollati, nessuna applicazione automatica (vedi «Trasferimento tra PC»).
- Nessun contatto con i server dei giochi e nessuna lettura della memoria dei processi: solo il nome dei processi in esecuzione.

### Interfaccia
Minimal prima di tutto, con un tocco metallico e tecnico (richieste del 28 novembre 2026: lo stile di jessearchive.it come riferimento generale, non da copiare; uno stile da HUD è risultato troppo futuristico):
- nero, superfici scure con un leggero riflesso in alto, linee sottili per separare; niente texture, griglie o angoli tagliati;
- un solo colore di segnale, il verde clorofilla (`#4fe01b`): azione principale, gioco selezionato, stato «in esecuzione», preset «In uso»; giallo per «Da verificare», rosso solo per confermare un'eliminazione;
- solo font di Windows, nessun download: Segoe UI Variable per il testo e i titoli, Cascadia Mono per date e percorsi;
- logo scelto dall'utente (`logo.jpg` nella radice del progetto), ritagliato quadrato: icona del programma (`src-tauri/icon.ico`, da 16 a 256 px) e immagine accanto al nome in alto a sinistra (`src/assets/logo.png`);
- sotto il titolo, quattro dati in fila (stato, file, percorsi, ultimo preset); per ogni preset «Applica», «Rinomina» (nella riga), «Esporta» ed «Elimina» (con conferma nella riga), attenuati finché la riga non è puntata; le copie automatiche sono raccolte e chiuse sotto i preset;
- sotto la descrizione di ogni gioco, la cartella dove JLoadout ha trovato le impostazioni su questo PC (la più interna che le contiene tutte, per esempio quella con le cartelle degli account), con «Apri cartella» che la mostra in Esplora file; il percorso si calcola nel backend, mai preso dall'interfaccia;
- stato dei giochi e «In uso» aggiornati ogni 4 secondi mentre la finestra è visibile;
- «Aggiungi gioco» in fondo all'elenco dei giochi, «Importa preset» in basso; un `.jloadout` trascinato ovunque sulla finestra viene importato;
- sotto i 760 px di larghezza l'elenco dei giochi passa in alto; animazioni disattivate con «riduci movimento».

## 6. Test
- **Mai le cartelle reali dei giochi nei test**: radici finte in directory temporanee con file sintetici; nell'app le variabili `JLOADOUT_ROOT_<NOME>` e `JLOADOUT_DATA`.
- Test Rust per rilevamento, account, include ed esclusi, junction non seguite, snapshot, deduplicazione, eliminazione, contenuti danneggiati, ripristino con errore a metà e manifest manomessi. Per M2: rinomina, copie automatiche limitate, «In uso», annullamento, giochi aggiunti (solo file della cartella, esclusi i nomi da credenziali), esportazione e importazione tra due «PC» finti, file manomessi, estranei o troppo grandi rifiutati; giochi aperti proposti (librerie, strumenti esclusi, giochi già noti esclusi) e cartelle proposte nell'ordine giusto senza contare i file da credenziali.
- Test delle definizioni dei giochi (schema, radici ammesse, esclusi obbligatori).
- Test dell'interfaccia con jsdom come in Jesse's Archive.
- CI GitHub Actions su Windows: `tsc`, formattazione, `cargo test`, clippy, traduzioni (compresi i messaggi del backend, controllati contro il codice Rust) e definizioni dei giochi.
- Collaudo manuale su PC reale, gioco per gioco, prima di dichiararlo supportato.

## 7. Tappe

| Tappa | Contenuto | Fatto quando |
|---|---|---|
| M0 · Base | Progetto Tauri, CI, formattazione, traduzioni IT/EN, AGENTS.md | La finestra vuota parte e la CI è verde (fatto) |
| M1 · Motore | Definizioni, rilevamento cartelle, snapshot, archivio, ripristino sicuro, test; prima interfaccia per salvare, ripristinare ed eliminare | Snapshot e ripristino funzionano sulle radici finte (fatto; rilevamento Steam rimandato al primo gioco Steam) |
| M2 · Preset | Preset con nome e rinomina, «Applica» con un clic e «Annulla», giochi aggiunti dall'utente, giochi aperti proposti con le cartelle probabili, esporta/importa `.jloadout` con trascinamento; poi confronto | Fatto su radici finte (28 novembre 2026); cartelle proposte controllate sui giochi installati del PC reale; gioco aperto proposto con la cartella giusta provato con Elden Ring sul PC reale (28 novembre 2026); trascinamento di un `.jloadout` ed esportazione/importazione di Fortnite provati sul PC reale (28 novembre 2026); collaudo di Rainbow Six Siege sul PC reale (28 novembre 2026); **Da verificare** su PC reale: trasferimento su un secondo PC |
| M3 · Uscita | Setup, aggiornamento firmato, pagina sul sito, annuncio | Prima versione pubblica (0.1.0) |
| M4 · Comodità | Snapshot alla chiusura del gioco, cartella cloud, altri giochi integrati, apertura dei `.jloadout` con doppio clic (associazione nel setup) | Versioni successive |

## 8. Da decidere
- **Logo** (il nome è JLoadout, deciso il 28 novembre 2026).
- Pagina sul sito attuale (`jessearchive.it/jloadout/`) o sito separato.
