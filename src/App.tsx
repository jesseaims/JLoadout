import { useCallback, useEffect, useRef, useState } from 'react';
import { api, type GameView, type Snapshot } from './api';
import { LANGUAGES, getLanguage, isLang, locale, setLanguage, t, translateMessage } from './i18n';

const POLL_MS = 4000;
const TOAST_MS = 6000;

type Toast = { text: string; tone: 'ok' | 'error' };
type Confirm = { id: string; action: 'restore' | 'delete' };

const fileCount = (n: number) => (n === 1 ? t('1 file') : t('{n} file', { n }));
const snapshotCount = (n: number) => (n === 1 ? t('1 snapshot') : t('{n} snapshot', { n }));

function formatDate(ms: number) {
  return new Intl.DateTimeFormat(locale(), { dateStyle: 'medium', timeStyle: 'short' }).format(
    new Date(ms),
  );
}

export default function App() {
  const [games, setGames] = useState<GameView[] | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [snapshots, setSnapshots] = useState<Snapshot[]>([]);
  const [name, setName] = useState('');
  const [busy, setBusy] = useState<string | null>(null);
  const [confirm, setConfirm] = useState<Confirm | null>(null);
  const [toast, setToast] = useState<Toast | null>(null);
  const toastTimer = useRef<number | undefined>(undefined);

  const notify = useCallback((text: string, tone: Toast['tone'] = 'ok') => {
    setToast({ text, tone });
    window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), TOAST_MS);
  }, []);

  const loadGames = useCallback(async () => {
    try {
      const list = await api.games();
      setGames(list);
      setLoadError(null);
      setSelected((current) => current ?? (list.find((g) => g.detected) ?? list[0])?.id ?? null);
    } catch (e) {
      setLoadError(translateMessage(e));
    }
  }, []);

  const loadSnapshots = useCallback(
    async (game: string) => {
      try {
        setSnapshots(await api.snapshots(game));
      } catch (e) {
        setSnapshots([]);
        notify(translateMessage(e), 'error');
      }
    },
    [notify],
  );

  // Live status (installed, running, files) while the window is visible.
  useEffect(() => {
    void loadGames();
    const timer = window.setInterval(() => {
      if (document.visibilityState === 'visible') void loadGames();
    }, POLL_MS);
    return () => window.clearInterval(timer);
  }, [loadGames]);

  useEffect(() => {
    setConfirm(null);
    setName('');
    if (selected) void loadSnapshots(selected);
  }, [selected, loadSnapshots]);

  const game = games?.find((g) => g.id === selected) ?? null;

  async function run(key: string, work: () => Promise<string>) {
    setBusy(key);
    try {
      notify(await work());
    } catch (e) {
      notify(translateMessage(e), 'error');
    } finally {
      setBusy(null);
      setConfirm(null);
      if (selected) await loadSnapshots(selected);
      await loadGames();
    }
  }

  const save = (g: GameView) =>
    run('save', async () => {
      const snap = await api.create(g.id, name);
      setName('');
      return t('Snapshot salvato: {files}.', { files: fileCount(snap.files.length) });
    });

  const restore = (g: GameView, id: string) =>
    run(`restore:${id}`, async () => {
      const outcome = await api.restore(g.id, id);
      const n = outcome.changed.length;
      if (n === 0) return t('Niente da cambiare: le impostazioni sono già queste.');
      return n === 1
        ? t('Impostazioni ripristinate: 1 file cambiato.')
        : t('Impostazioni ripristinate: {n} file cambiati.', { n });
    });

  const remove = (g: GameView, id: string) =>
    run(`delete:${id}`, async () => {
      await api.remove(g.id, id);
      return t('Snapshot eliminato.');
    });

  return (
    <div className="shell">
      <aside className="rail">
        <div className="wordmark" aria-label="JLoadout">
          <span>J</span>Loadout
        </div>
        <nav className="games" aria-label={t('Giochi')}>
          {games?.map((g) => (
            <button
              key={g.id}
              type="button"
              className="game"
              aria-current={g.id === selected ? 'true' : undefined}
              onClick={() => setSelected(g.id)}
            >
              <span
                className={`dot${g.running ? ' live' : g.detected ? ' on' : ''}`}
                aria-hidden="true"
              />
              <span className="game-name">{g.name}</span>
              <span className="game-meta">
                {g.running
                  ? t('In esecuzione')
                  : g.detected
                    ? snapshotCount(g.snapshots)
                    : t('Non trovato')}
              </span>
            </button>
          ))}
        </nav>
        <label className="language">
          <span>{t('Lingua')}</span>
          <select
            value={getLanguage()}
            onChange={(e) => {
              if (isLang(e.target.value)) void setLanguage(e.target.value).catch(() => {});
            }}
          >
            {LANGUAGES.map((l) => (
              <option key={l.code} value={l.code}>
                {l.name}
              </option>
            ))}
          </select>
        </label>
      </aside>

      <main className="stage">
        {loadError && <p className="banner">{loadError}</p>}
        {game && (
          <GamePanel
            key={game.id}
            game={game}
            snapshots={snapshots}
            name={name}
            setName={setName}
            busy={busy}
            confirm={confirm}
            setConfirm={setConfirm}
            onSave={() => void save(game)}
            onRestore={(id) => void restore(game, id)}
            onDelete={(id) => void remove(game, id)}
          />
        )}
      </main>

      <div className="toast-region" aria-live="polite">
        {toast && <div className={`toast ${toast.tone}`}>{toast.text}</div>}
      </div>
    </div>
  );
}

interface PanelProps {
  game: GameView;
  snapshots: Snapshot[];
  name: string;
  setName: (value: string) => void;
  busy: string | null;
  confirm: Confirm | null;
  setConfirm: (value: Confirm | null) => void;
  onSave: () => void;
  onRestore: (id: string) => void;
  onDelete: (id: string) => void;
}

function GamePanel(props: PanelProps) {
  const { game, snapshots, busy, confirm } = props;
  const notes = game.notes[getLanguage()];
  const canSave = game.files > 0 && !busy;

  return (
    <section className="panel" aria-labelledby="game-title">
      <header className="panel-head">
        <h1 id="game-title" className="title">
          {game.name}
        </h1>
        <div className="chips">
          {game.running && <span className="chip live">{t('In esecuzione')}</span>}
          {!game.detected && <span className="chip">{t('Non trovato su questo PC')}</span>}
          {game.detected && <span className="chip">{fileCount(game.files)}</span>}
          {!game.verified && (
            <span className="chip warn" title={t('Percorsi non ancora collaudati su un PC reale.')}>
              {t('Da verificare')}
            </span>
          )}
        </div>
        <p className="notes">{notes}</p>
      </header>

      {!game.detected ? (
        <p className="empty">
          {t(
            'Non trovato su questo PC. Se il gioco è installato, le sue impostazioni sono in una cartella che JLoadout non conosce ancora.',
          )}
        </p>
      ) : game.files === 0 ? (
        <p className="empty">
          {t(
            'Il gioco è installato ma non ha ancora file di impostazioni: avvialo una volta e cambia un’opzione.',
          )}
        </p>
      ) : (
        <form
          className="save"
          onSubmit={(e) => {
            e.preventDefault();
            if (canSave) props.onSave();
          }}
        >
          <input
            value={props.name}
            maxLength={80}
            onChange={(e) => props.setName(e.target.value)}
            placeholder={t('Nome dello snapshot (facoltativo)')}
            aria-label={t('Nome dello snapshot (facoltativo)')}
          />
          <button type="submit" className="primary" disabled={!canSave}>
            {busy === 'save' ? t('Salvataggio…') : t('Salva le impostazioni')}
          </button>
        </form>
      )}

      <h2 className="section">{t('Snapshot salvati')}</h2>
      {snapshots.length === 0 ? (
        <p className="empty">
          {t(
            'Nessuno snapshot. Salva le impostazioni attuali per poterle ripristinare quando vuoi.',
          )}
        </p>
      ) : (
        <ol className="timeline">
          {snapshots.map((snap) => {
            const asking = confirm?.id === snap.id ? confirm.action : null;
            return (
              <li key={snap.id} className={`snap${asking ? ' asking' : ''}`}>
                <span className="node" aria-hidden="true" />
                <div className="snap-body">
                  <div className="snap-head">
                    <time dateTime={new Date(snap.created).toISOString()}>
                      {formatDate(snap.created)}
                    </time>
                    <span className="snap-name">{snap.name ?? t('Senza nome')}</span>
                    {snap.kind === 'before_restore' && (
                      <span className="chip">{t('Prima del ripristino')}</span>
                    )}
                  </div>
                  <details>
                    <summary>{fileCount(snap.files.length)}</summary>
                    <ul className="paths">
                      {snap.files.map((f) => (
                        <li key={`${f.root}/${f.path}`}>{f.path}</li>
                      ))}
                    </ul>
                  </details>
                  {asking && (
                    <p className="ask">
                      {asking === 'restore'
                        ? t(
                            'Ripristinare questo snapshot? Le impostazioni attuali vengono salvate prima.',
                          )
                        : t('Eliminare questo snapshot? Non si può annullare.')}
                    </p>
                  )}
                </div>
                <div className="snap-actions">
                  {asking ? (
                    <>
                      <button
                        type="button"
                        className={asking === 'delete' ? 'danger' : 'strong'}
                        disabled={!!busy}
                        onClick={() =>
                          asking === 'restore' ? props.onRestore(snap.id) : props.onDelete(snap.id)
                        }
                      >
                        {asking === 'restore' ? t('Ripristina') : t('Elimina')}
                      </button>
                      <button type="button" onClick={() => props.setConfirm(null)}>
                        {t('Annulla')}
                      </button>
                    </>
                  ) : (
                    <>
                      <button
                        type="button"
                        disabled={!!busy || game.running}
                        title={
                          game.running
                            ? t('Chiudi {game} per ripristinare.', { game: game.name })
                            : undefined
                        }
                        onClick={() => props.setConfirm({ id: snap.id, action: 'restore' })}
                      >
                        {t('Ripristina')}
                      </button>
                      <button
                        type="button"
                        className="quiet"
                        disabled={!!busy}
                        onClick={() => props.setConfirm({ id: snap.id, action: 'delete' })}
                      >
                        {t('Elimina')}
                      </button>
                    </>
                  )}
                </div>
              </li>
            );
          })}
        </ol>
      )}
    </section>
  );
}
