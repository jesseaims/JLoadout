import { useCallback, useEffect, useRef, useState } from 'react';
import { api, type GameView, type Snapshot } from './api';
import { LANGUAGES, getLanguage, isLang, locale, setLanguage, t, translateMessage } from './i18n';

const POLL_MS = 4000;
const TOAST_MS = 6000;

type Toast = { text: string; tone: 'ok' | 'error' };
type Confirm = { id: string; action: 'restore' | 'delete' };

const fileCount = (n: number) => (n === 1 ? t('1 file') : t('{n} file', { n }));
const snapshotCount = (n: number) => (n === 1 ? t('1 snapshot') : t('{n} snapshot', { n }));
const savedLine = (n: number) =>
  n === 0
    ? t('Nessuno snapshot salvato.')
    : n === 1
      ? t('1 snapshot salvato.')
      : t('{n} snapshot salvati.', { n });

function formatDate(ms: number) {
  return new Intl.DateTimeFormat(locale(), { dateStyle: 'medium', timeStyle: 'short' }).format(
    new Date(ms),
  );
}

// Line icons drawn on a 16px grid, stroked with the current text colour.
const ICONS = {
  arrow: 'M3 8h10M9 4l4 4-4 4',
  restore: 'M3 3v4h4M3.5 7A5 5 0 1 1 4 10.5',
  folder: 'M2 4.5h4l1.5 1.5H14v6.5H2z',
  check: 'M3 8.5l3 3 7-7',
};

function Icon({ name }: { name: keyof typeof ICONS }) {
  return (
    <svg className="icon" viewBox="0 0 16 16" aria-hidden="true">
      <path d={ICONS[name]} />
    </svg>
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
        <div className="brand" aria-label="JLoadout">
          JLoadout<span className="period">.</span>
        </div>
        <nav className="games" aria-labelledby="games-label">
          <p id="games-label" className="eyebrow">
            <span aria-hidden="true" />
            {t('Giochi')}
          </p>
          {games?.map((g) => (
            <button
              key={g.id}
              type="button"
              className="game"
              aria-current={g.id === selected ? 'true' : undefined}
              onClick={() => setSelected(g.id)}
            >
              <span className="game-name">{g.name}</span>
              <span className={`game-meta${g.running ? ' live' : ''}`}>
                <span
                  className={`dot${g.running ? ' live' : g.detected ? ' on' : ''}`}
                  aria-hidden="true"
                />
                {g.running
                  ? t('In esecuzione')
                  : g.detected
                    ? snapshotCount(g.snapshots)
                    : t('Non trovato')}
              </span>
            </button>
          ))}
        </nav>
        <div className="rail-foot">
          <span className="pill">
            <span className="dot live-static" aria-hidden="true" />
            {t('Tutto in locale')}
          </span>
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
        </div>
      </aside>

      <main className="stage">
        {loadError && <p className="note error">{loadError}</p>}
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
        {toast && (
          <div className={`toast ${toast.tone}`}>
            {toast.tone === 'ok' && <Icon name="check" />}
            {toast.text}
          </div>
        )}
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

// Decorative: the same facts are given in text by the panel.
function Plate({ game, last }: { game: GameView; last: Snapshot | undefined }) {
  return (
    <div className={`plate-stage${game.running ? ' running' : ''}`} aria-hidden="true">
      <span className="plate-tag mono">{game.id} / jloadout</span>
      <div className="plate">
        <div className="plate-face">
          <span className="screw" />
          <span className="screw" />
          <span className="ring">
            <Icon name="restore" />
          </span>
          <span className="monogram">
            J <i>/</i> L
          </span>
          <span className="plate-label mono">{fileCount(game.files)}</span>
        </div>
      </div>
      <div className="float float-hash">
        <span className="dot red" />
        <div>
          <b>SHA-256</b>
          <span className="mono">{t('Contenuti verificati')}</span>
        </div>
      </div>
      <div className="float float-last">
        <Icon name="folder" />
        <div>
          <b>{last ? formatDate(last.created) : '—'}</b>
          <span className="mono">{t('Ultimo snapshot')}</span>
        </div>
      </div>
    </div>
  );
}

function GamePanel(props: PanelProps) {
  const { game, snapshots, busy, confirm } = props;
  const notes = game.notes[getLanguage()];
  const canSave = game.files > 0 && !busy;

  return (
    <section className="panel" aria-labelledby="game-title">
      <div className="hero">
        <div className="hero-copy">
          <p className="eyebrow">
            <span aria-hidden="true" />
            {game.detected ? t('Rilevato') : t('Non trovato su questo PC')}
          </p>
          <h1 id="game-title" className="title">
            {game.name}
            <span className="period">.</span>
            <span className="title-sub">{savedLine(snapshots.length)}</span>
          </h1>
          <p className="lead">{notes}</p>
        </div>
        <Plate game={game} last={snapshots[0]} />
      </div>

      {!game.detected ? (
        <p className="note">
          {t(
            'Non trovato su questo PC. Se il gioco è installato, le sue impostazioni sono in una cartella che JLoadout non conosce ancora.',
          )}
        </p>
      ) : game.files === 0 ? (
        <p className="note">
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
            <Icon name="arrow" />
          </button>
        </form>
      )}

      <ul className="status">
        {game.running && (
          <li className="live">
            <span className="dot live" aria-hidden="true" />
            {t('In esecuzione')}
          </li>
        )}
        {game.detected && <li>{fileCount(game.files)}</li>}
        {game.verified ? (
          <li>{t('Verificato')}</li>
        ) : (
          <li className="warn" title={t('Percorsi non ancora collaudati su un PC reale.')}>
            {t('Da verificare')}
          </li>
        )}
      </ul>

      <div className="section-head">
        <p className="eyebrow">
          <span aria-hidden="true" />
          {t('Cronologia')}
        </p>
        <h2>{t('Snapshot salvati')}</h2>
      </div>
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
                    <span className="snap-name">{snap.name ?? t('Senza nome')}</span>
                    {snap.kind === 'before_restore' && (
                      <span className="tag">{t('Prima del ripristino')}</span>
                    )}
                  </div>
                  <div className="snap-meta">
                    <time dateTime={new Date(snap.created).toISOString()}>
                      {formatDate(snap.created)}
                    </time>
                    <details>
                      <summary>{fileCount(snap.files.length)}</summary>
                      <ul className="paths">
                        {snap.files.map((f) => (
                          <li key={`${f.root}/${f.path}`}>{f.path}</li>
                        ))}
                      </ul>
                    </details>
                  </div>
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
                        className="primary"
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
                        <Icon name="restore" />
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
