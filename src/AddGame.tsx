import { useEffect, useState } from 'react';
import { api, type Candidate, type Suggestion } from './api';
import { t, translateMessage } from './i18n';
import { Icon, fileCount, formatDate } from './ui';

interface Props {
  /** A running game noticed by JLoadout: name and program are filled in and the
   *  likely settings folders are proposed. */
  found?: Candidate | null;
  onAdded: (id: string, name: string) => void;
  onCancel: () => void;
  /** The noticed program is not a game: stop proposing it. */
  onIgnore?: () => void;
  onError: (text: string) => void;
}

/* A game JLoadout does not know: the user points it at the settings folder. */
export default function AddGame({ found, onAdded, onCancel, onIgnore, onError }: Props) {
  const [name, setName] = useState(found?.name ?? '');
  const [folder, setFolder] = useState('');
  const [include, setInclude] = useState('');
  const [process, setProcess] = useState(found?.process ?? '');
  const [busy, setBusy] = useState(false);
  // null while searching.
  const [suggestions, setSuggestions] = useState<Suggestion[] | null>(found ? null : []);

  // Propose the folders where the game probably keeps its settings; the most
  // likely one is chosen, the user can pick another.
  useEffect(() => {
    if (!found) return;
    let live = true;
    api
      .suggest(found)
      .then((list) => {
        if (!live) return;
        setSuggestions(list);
        if (list[0]) {
          setFolder(list[0].folder);
          setInclude(list[0].include);
        }
      })
      .catch(() => {
        if (live) setSuggestions([]);
      });
    return () => {
      live = false;
    };
  }, [found]);

  const pick = async (which: 'folder' | 'program') => {
    try {
      const picked = which === 'folder' ? await api.pickFolder() : await api.pickProgram();
      if (picked) (which === 'folder' ? setFolder : setProcess)(picked);
    } catch (e) {
      onError(translateMessage(e));
    }
  };

  const submit = async () => {
    setBusy(true);
    try {
      const id = await api.addGame({ name, folder, include, process });
      onAdded(id, name.trim());
    } catch (e) {
      onError(translateMessage(e));
    } finally {
      setBusy(false);
    }
  };

  const proposed = suggestions?.some((s) => s.folder === folder) ?? false;

  return (
    <section className="panel" aria-labelledby="add-title">
      <h1 id="add-title" className="title">
        {found ? t('Aggiungi {game}', { game: found.name }) : t('Aggiungi un gioco')}
      </h1>
      <p className="lead">
        {found
          ? t(
              '{game} è aperto e JLoadout non lo conosce ancora. Qui sotto ci sono le cartelle dove potrebbe salvare le impostazioni, la più probabile per prima: controlla e conferma.',
              { game: found.name },
            )
          : t(
              'Scegli la cartella dove il gioco salva le impostazioni. JLoadout copia i file che stanno direttamente in quella cartella, non le sottocartelle, e salta sempre i file che sembrano contenere dati di accesso.',
            )}
      </p>

      <form
        className="form"
        onSubmit={(e) => {
          e.preventDefault();
          if (!busy) void submit();
        }}
      >
        <label className="row">
          <span className="row-label">{t('Nome')}</span>
          <span className="field">
            <input
              value={name}
              maxLength={60}
              onChange={(e) => setName(e.target.value)}
              placeholder={t('Per esempio Counter-Strike 2')}
              autoFocus={!found}
            />
          </span>
        </label>

        <div className="row">
          <span className="row-label">{t('Cartella delle impostazioni')}</span>
          {found && suggestions === null && (
            <span className="row-help">{t('Cerco le cartelle delle impostazioni…')}</span>
          )}
          {suggestions && suggestions.length > 0 && (
            <div className="suggestions" role="radiogroup" aria-label={t('Cartelle proposte')}>
              {suggestions.map((s) => (
                <button
                  key={s.folder}
                  type="button"
                  role="radio"
                  aria-checked={s.folder === folder}
                  className="suggestion"
                  onClick={() => {
                    setFolder(s.folder);
                    setInclude(s.include);
                  }}
                >
                  <span className="suggestion-mark" aria-hidden="true">
                    {s.folder === folder && <Icon name="check" />}
                  </span>
                  <span className="suggestion-body">
                    <span className="mono">{s.folder}</span>
                    <span className="suggestion-meta">
                      {fileCount(s.files)}
                      {s.include && ` (${s.include})`}
                      {s.modified !== null &&
                        `, ${t('modificati il {date}', { date: formatDate(s.modified) })}`}
                    </span>
                  </span>
                </button>
              ))}
            </div>
          )}
          {found && suggestions?.length === 0 && (
            <span className="row-help">
              {t('Non ho trovato cartelle di impostazioni per questo gioco: scegline una tu.')}
            </span>
          )}
          <span className="pick">
            {!proposed && (
              <span className={`pick-value${folder ? '' : ' empty'}`}>
                {folder || t('Nessuna cartella scelta')}
              </span>
            )}
            <button type="button" onClick={() => void pick('folder')}>
              <Icon name="folder" />
              {found ? t('Un’altra cartella…') : t('Scegli cartella…')}
            </button>
          </span>
        </div>

        <label className="row">
          <span className="row-label">
            {t('Tipi di file')} <i>{t('facoltativo')}</i>
          </span>
          <span className="field">
            <input
              value={include}
              onChange={(e) => setInclude(e.target.value)}
              placeholder={t('Tutti i file. Per limitarli: *.ini, *.cfg')}
            />
          </span>
        </label>

        <div className="row">
          <span className="row-label">
            {t('Programma del gioco')} <i>{t('facoltativo')}</i>
          </span>
          <span className="pick">
            <span className="field">
              <input
                value={process}
                onChange={(e) => setProcess(e.target.value)}
                placeholder="game.exe"
                aria-label={t('Programma del gioco')}
              />
            </span>
            <button type="button" onClick={() => void pick('program')}>
              {t('Scegli…')}
            </button>
          </span>
          <span className="row-help">
            {t('Serve a non applicare un preset mentre il gioco è aperto.')}
          </span>
        </div>

        <div className="form-actions">
          <button type="submit" className="primary" disabled={busy || !name.trim() || !folder}>
            <Icon name="plus" />
            {t('Aggiungi gioco')}
          </button>
          <button type="button" className="quiet" onClick={onCancel}>
            {t('Annulla')}
          </button>
          {onIgnore && (
            <button type="button" className="quiet push-right" onClick={onIgnore}>
              {t('Non è un gioco, ignora')}
            </button>
          )}
        </div>
      </form>
    </section>
  );
}
