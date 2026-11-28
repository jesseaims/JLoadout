import type { Dictionary } from '../i18n';

// English. Keys are the Italian source strings (see src/i18n.ts).
const dictionary: Dictionary = {
  // Interface
  '1 file': '1 file',
  '{n} file': '{n} files',
  '1 snapshot': '1 snapshot',
  '{n} snapshot': '{n} snapshots',
  '1 snapshot salvato.': '1 snapshot saved.',
  '{n} snapshot salvati.': '{n} snapshots saved.',
  Annulla: 'Cancel',
  'Contenuti verificati': 'Verified contents',
  Cronologia: 'History',
  'Chiudi {game} per ripristinare.': 'Close {game} to restore.',
  'Da verificare': 'To be verified',
  Elimina: 'Delete',
  'Eliminare questo snapshot? Non si può annullare.':
    'Delete this snapshot? This cannot be undone.',
  Giochi: 'Games',
  'Il gioco è installato ma non ha ancora file di impostazioni: avvialo una volta e cambia un’opzione.':
    'The game is installed but has no settings files yet: start it once and change an option.',
  'Impostazioni ripristinate: 1 file cambiato.': 'Settings restored: 1 file changed.',
  'Impostazioni ripristinate: {n} file cambiati.': 'Settings restored: {n} files changed.',
  'In esecuzione': 'Running',
  Lingua: 'Language',
  'Nessuno snapshot. Salva le impostazioni attuali per poterle ripristinare quando vuoi.':
    'No snapshots yet. Save the current settings to restore them whenever you want.',
  'Nessuno snapshot salvato.': 'No snapshots saved.',
  'Niente da cambiare: le impostazioni sono già queste.':
    'Nothing to change: these are already the current settings.',
  'Nome dello snapshot (facoltativo)': 'Snapshot name (optional)',
  'Non trovato': 'Not found',
  'Non trovato su questo PC': 'Not found on this PC',
  'Non trovato su questo PC. Se il gioco è installato, le sue impostazioni sono in una cartella che JLoadout non conosce ancora.':
    'Not found on this PC. If the game is installed, its settings are in a folder JLoadout does not know yet.',
  'Percorsi non ancora collaudati su un PC reale.': 'Paths not yet tested on a real PC.',
  'Prima del ripristino': 'Before restore',
  Rilevato: 'Detected',
  Ripristina: 'Restore',
  'Ripristinare questo snapshot? Le impostazioni attuali vengono salvate prima.':
    'Restore this snapshot? The current settings are saved first.',
  'Salva le impostazioni': 'Save settings',
  'Salvataggio…': 'Saving…',
  'Senza nome': 'Untitled',
  'Snapshot eliminato.': 'Snapshot deleted.',
  'Snapshot salvati': 'Saved snapshots',
  'Snapshot salvato: {files}.': 'Snapshot saved: {files}.',
  'Tutto in locale': 'Everything stays local',
  'Ultimo snapshot': 'Latest snapshot',
  Verificato: 'Verified',

  // Backend messages (src/locales/runtime-keys.mjs)
  'Cartella dei dati non trovata (LOCALAPPDATA)': 'Data folder not found (LOCALAPPDATA)',
  'Impostazioni non salvate: {error}': 'Preferences not saved: {error}',
  'Lingua non supportata': 'Unsupported language',
  'Errore interno': 'Internal error',
  'Definizione del gioco non valida: {id} ({detail})': 'Invalid game definition: {id} ({detail})',
  'Gioco sconosciuto: {id}': 'Unknown game: {id}',
  'Percorso non sicuro: {path}': 'Unsafe path: {path}',
  'Cartella non leggibile: {path} ({error})': 'Folder not readable: {path} ({error})',
  'Elenco dei processi non disponibile': 'Process list not available',
  'Archivio degli snapshot non leggibile: {error}': 'Snapshot store not readable: {error}',
  'Snapshot non salvato: {error}': 'Snapshot not saved: {error}',
  'Snapshot danneggiato: {path}': 'Damaged snapshot: {path}',
  'Snapshot non trovato': 'Snapshot not found',
  'Snapshot non eliminato: {error}': 'Snapshot not deleted: {error}',
  'Nessun file di impostazioni trovato per {game}.': 'No settings files found for {game}.',
  'File non leggibile: {path} ({error})': 'File not readable: {path} ({error})',
  'Chiudi {game} prima di ripristinare le impostazioni.':
    'Close {game} before restoring its settings.',
  'Snapshot non valido: {path}': 'Invalid snapshot: {path}',
  "Ripristino annullato: {path} non scritto ({error}). I file sono tornati com'erano.":
    'Restore cancelled: {path} not written ({error}). The files are back as they were.',
  'Ripristino interrotto: {path} non scritto ({error}). Le impostazioni precedenti sono nello snapshot «Prima del ripristino».':
    'Restore stopped: {path} not written ({error}). The previous settings are in the “Before restore” snapshot.',
};

export default dictionary;
