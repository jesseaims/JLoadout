import { useCallback, useEffect, useRef, useState } from 'react';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { api, type Candidate, type GameView, type Imported, type Snapshot } from './api';
import AddGame from './AddGame';
import logo from './assets/logo.png';
import GamePanel from './GamePanel';
import { LANGUAGES, getLanguage, isLang, setLanguage, t, translateMessage } from './i18n';
import { Icon, presetCount } from './ui';

const POLL_MS = 4000;
const TOAST_MS = 7000;
const ADD = '+add';
const IGNORED_KEY = 'jloadout.ignored';

/** Programs the user said are not games (lowercase names), kept on this PC. */
function readIgnored(): string[] {
  try {
    const list: unknown = JSON.parse(localStorage.getItem(IGNORED_KEY) ?? '[]');
    return Array.isArray(list) ? list.filter((x): x is string => typeof x === 'string') : [];
  } catch {
    return [];
  }
}

type Toast = {
  text: string;
  tone: 'ok' | 'error';
  action?: { label: string; run: () => void };
};

export default function App() {
  const [games, setGames] = useState<GameView[] | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [snapshots, setSnapshots] = useState<Snapshot[]>([]);
  const [busy, setBusy] = useState<string | null>(null);
  const [toast, setToast] = useState<Toast | null>(null);
  const [dropping, setDropping] = useState(false);
  // Running games JLoadout does not know, and the one being added.
  const [found, setFound] = useState<Candidate[]>([]);
  const [ignored, setIgnored] = useState<string[]>(readIgnored);
  const [adding, setAdding] = useState<Candidate | null>(null);
  const toastTimer = useRef<number | undefined>(undefined);
  // The selection when an operation ends (it may have changed meanwhile).
  const selectedRef = useRef<string | null>(null);
  selectedRef.current = selected;

  const notify = useCallback(
    (text: string, tone: Toast['tone'] = 'ok', action?: Toast['action']) => {
      setToast({ text, tone, action });
      window.clearTimeout(toastTimer.current);
      toastTimer.current = window.setTimeout(() => setToast(null), TOAST_MS);
    },
    [],
  );
  const fail = useCallback((e: unknown) => notify(translateMessage(e), 'error'), [notify]);

  const loadGames = useCallback(async () => {
    try {
      const list = await api.games();
      setGames(list);
      setLoadError(null);
      setSelected(
        (current) =>
          (current === ADD || list.some((g) => g.id === current) ? current : null) ??
          (list.find((g) => g.detected) ?? list[0])?.id ??
          null,
      );
    } catch (e) {
      setLoadError(translateMessage(e));
    }
    // Games noticed while they run; a failure here only hides the suggestion.
    api
      .running()
      .then(setFound)
      .catch(() => setFound([]));
  }, []);

  const loadSnapshots = useCallback(
    async (game: string) => {
      try {
        setSnapshots(await api.snapshots(game));
      } catch (e) {
        setSnapshots([]);
        fail(e);
      }
    },
    [fail],
  );

  // Live status (installed, running, files) while the window is visible.
  useEffect(() => {
    void loadGames();
    const timer = window.setInterval(() => {
      if (document.visibilityState === 'visible') void loadGames();
    }, POLL_MS);
    return () => window.clearInterval(timer);
  }, [loadGames]);

  // Presets of the selected game, refreshed too: "In use" follows changes made in
  // the game.
  useEffect(() => {
    setSnapshots([]);
    if (!selected || selected === ADD) return;
    let live = true;
    void loadSnapshots(selected);
    const timer = window.setInterval(() => {
      if (document.visibilityState !== 'visible') return;
      api
        .snapshots(selected)
        .then((list) => {
          if (live) setSnapshots(list);
        })
        .catch(() => {});
    }, POLL_MS);
    return () => {
      live = false;
      window.clearInterval(timer);
    };
  }, [selected, loadSnapshots]);

  const game = games?.find((g) => g.id === selected) ?? null;
  const newGames = found.filter((c) => !ignored.includes(c.process.toLowerCase()));

  const startAdding = (candidate: Candidate | null) => {
    setAdding(candidate);
    setSelected(ADD);
  };

  const ignore = (candidate: Candidate) => {
    const next = [...ignored, candidate.process.toLowerCase()];
    setIgnored(next);
    try {
      localStorage.setItem(IGNORED_KEY, JSON.stringify(next));
    } catch {
      // Not saved: it shows up again next time.
    }
    setAdding(null);
    setSelected(games?.[0]?.id ?? null);
  };

  /** Runs one operation; resolves to false if it failed. */
  async function run(key: string, work: () => Promise<void>): Promise<boolean> {
    setBusy(key);
    try {
      await work();
      return true;
    } catch (e) {
      fail(e);
      return false;
    } finally {
      setBusy(null);
      await loadGames();
      const now = selectedRef.current;
      if (now && now !== ADD) {
        // Quiet refresh: the game may have just been removed.
        await api
          .snapshots(now)
          .then((list) => {
            if (selectedRef.current === now) setSnapshots(list);
          })
          .catch(() => {});
      }
    }
  }

  const imported = useCallback(
    (result: Imported) => {
      setSelected(result.game);
      notify(
        result.added === 0
          ? t('Questi preset di {game} ci sono già.', { game: result.name })
          : result.added === 1
            ? t('Importato 1 preset per {game}.', { game: result.name })
            : t('Importati {n} preset per {game}.', { n: result.added, game: result.name }),
      );
      void loadGames();
      void loadSnapshots(result.game);
    },
    [notify, loadGames, loadSnapshots],
  );

  const importPick = async () => {
    try {
      const result = await api.importPick();
      if (result) imported(result);
    } catch (e) {
      fail(e);
    }
  };

  // Dropping .jloadout files anywhere on the window imports them.
  useEffect(() => {
    let stop: (() => void) | undefined;
    let cancelled = false;
    getCurrentWebview()
      .onDragDropEvent(async (event) => {
        const kind = event.payload.type;
        if (kind === 'enter' || kind === 'over') setDropping(true);
        else if (kind === 'leave') setDropping(false);
        else if (kind === 'drop') {
          setDropping(false);
          for (const path of event.payload.paths) {
            try {
              imported(await api.importFile(path));
            } catch (e) {
              fail(e);
            }
          }
        }
      })
      .then((unlisten) => {
        if (cancelled) unlisten();
        else stop = unlisten;
      })
      .catch(() => {});
    return () => {
      cancelled = true;
      stop?.();
    };
  }, [imported, fail]);

  const apply = (g: GameView, snap: Snapshot) =>
    run(`apply:${snap.id}`, async () => {
      const outcome = await api.restore(g.id, snap.id);
      if (outcome.changed.length === 0) {
        notify(t('Niente da cambiare: le impostazioni sono già queste.'));
        return;
      }
      const backup = outcome.backup;
      notify(
        t('Preset applicato: {name}.', { name: snap.name ?? t('Prima del ripristino') }),
        'ok',
        backup
          ? {
              label: t('Annulla'),
              run: () =>
                void run('undo', async () => {
                  await api.undo(g.id, backup);
                  notify(t('Tornate le impostazioni di prima.'));
                }),
            }
          : undefined,
      );
    });

  const exportPresets = (g: GameView, ids: string[]) =>
    run('export', async () => {
      const file = await api.exportPresets(g.id, ids);
      if (file) notify(t('Esportato in {file}.', { file }));
    });

  return (
    <div className="shell">
      <aside className="rail">
        <div className="brand" aria-label="JLoadout">
          <img className="brand-logo" src={logo} alt="" width={28} height={28} />
          <span>
            <span className="brand-mark">J</span>Loadout
          </span>
        </div>
        <nav className="games" aria-labelledby="games-label">
          <p id="games-label" className="eyebrow">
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
                    ? presetCount(g.snapshots)
                    : t('Non trovato')}
              </span>
            </button>
          ))}
          {newGames.length > 0 && <p className="eyebrow found-label">{t('Aperti adesso')}</p>}
          {newGames.map((c) => (
            <button
              key={c.path}
              type="button"
              className="game found"
              aria-current={selected === ADD && adding?.path === c.path ? 'true' : undefined}
              onClick={() => startAdding(c)}
            >
              <span className="game-name">{c.name}</span>
              <span className="game-meta live">
                <span className="dot live" aria-hidden="true" />
                {t('Aperto, da aggiungere')}
              </span>
            </button>
          ))}
          <button
            type="button"
            className="game add"
            aria-current={selected === ADD && !adding ? 'true' : undefined}
            onClick={() => startAdding(null)}
          >
            <span className="game-name">
              <Icon name="plus" />
              {t('Aggiungi gioco')}
            </span>
          </button>
        </nav>
        <div className="rail-foot">
          <button type="button" className="import" onClick={() => void importPick()}>
            <Icon name="import" />
            {t('Importa preset')}
          </button>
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
        {selected === ADD ? (
          <AddGame
            key={adding?.path ?? 'manual'}
            found={adding}
            onIgnore={adding ? () => ignore(adding) : undefined}
            onAdded={(id, name) => {
              setAdding(null);
              notify(t('{game} aggiunto.', { game: name }));
              setSelected(id);
              void loadGames();
            }}
            onCancel={() => {
              setAdding(null);
              setSelected(games?.[0]?.id ?? null);
            }}
            onError={(text) => notify(text, 'error')}
          />
        ) : (
          game && (
            <GamePanel
              key={game.id}
              game={game}
              snapshots={snapshots}
              busy={busy}
              onSave={(name) =>
                run('save', async () => {
                  const snap = await api.create(game.id, name);
                  notify(t('Preset salvato: {name}.', { name: snap.name ?? '' }));
                })
              }
              onApply={(snap) => void apply(game, snap)}
              onRename={(id, name) =>
                run('rename', async () => {
                  await api.rename(game.id, id, name);
                })
              }
              onExport={(ids) => void exportPresets(game, ids)}
              onDelete={(id) =>
                void run('delete', async () => {
                  await api.remove(game.id, id);
                  notify(t('Preset eliminato.'));
                })
              }
              onOpenFolder={() => void api.openFolder(game.id).catch(fail)}
              onRemoveGame={() =>
                void run('remove-game', async () => {
                  await api.removeGame(game.id);
                  notify(t('{game} rimosso.', { game: game.name }));
                  setSelected(null);
                })
              }
            />
          )
        )}
      </main>

      {dropping && (
        <div className="drop" aria-hidden="true">
          <div className="drop-box">
            <Icon name="import" />
            {t('Rilascia per importare i preset')}
          </div>
        </div>
      )}

      <div className="toast-region" aria-live="polite">
        {toast && (
          <div className={`toast ${toast.tone}`}>
            {toast.tone === 'ok' && <Icon name="check" />}
            <span>{toast.text}</span>
            {toast.action && (
              <button
                type="button"
                className="toast-action"
                onClick={() => {
                  setToast(null);
                  toast.action?.run();
                }}
              >
                {toast.action.label}
              </button>
            )}
          </div>
        )}
      </div>
    </div>
  );
}
