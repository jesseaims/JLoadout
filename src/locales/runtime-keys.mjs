// Italian messages produced by the Rust backend and translated at display time by
// translateMessage() (src/i18n.ts). Keys with {placeholders} are matched as
// patterns. tests/i18n.test.mjs checks that every message in src-tauri/src is
// listed here and that every language translates all of them.
export const RUNTIME_KEYS = [
  // config.rs, i18n.rs, lib.rs
  'Cartella dei dati non trovata (LOCALAPPDATA)',
  'Impostazioni non salvate: {error}',
  'Lingua non supportata',
  'Errore interno',
  'Cartella non aperta: {error}',
  'Esportazione non riuscita: {error}',
  // games.rs
  'Definizione del gioco non valida: {id} ({detail})',
  'Gioco sconosciuto: {id}',
  'Percorso non sicuro: {path}',
  'Cartella non leggibile: {path} ({error})',
  // process.rs
  'Elenco dei processi non disponibile',
  // store.rs
  'Archivio degli snapshot non leggibile: {error}',
  'Snapshot non salvato: {error}',
  'Snapshot danneggiato: {path}',
  'Snapshot non trovato',
  'Snapshot non eliminato: {error}',
  'Nessun file di impostazioni trovato per {game}.',
  'File non leggibile: {path} ({error})',
  'Nome mancante',
  'Troppi file nella cartella di {game}: scegli la cartella delle sole impostazioni.',
  // restore.rs
  'Chiudi {game} prima di ripristinare le impostazioni.',
  'Snapshot non valido: {path}',
  "Ripristino annullato: {path} non scritto ({error}). I file sono tornati com'erano.",
  'Ripristino interrotto: {path} non scritto ({error}). Le impostazioni precedenti sono nello snapshot «Prima del ripristino».',
  // custom.rs
  'Cartella non valida: {path}',
  'Cartella non trovata: {path}',
  'Processo non valido: {name}',
  'Nome del gioco mancante',
  'Esiste già un gioco con questo nome: {name}',
  'Gioco non salvato: {error}',
  'Gioco non rimosso: {error}',
  // transfer.rs
  'Nessun preset da esportare',
  "Il file non è un'esportazione di JLoadout.",
  "File troppo grande per un'importazione.",
  '{game} non è ancora su questo PC: aggiungilo scegliendo la sua cartella, poi importa di nuovo il file.',
];
