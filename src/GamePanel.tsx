import { useState } from 'react';
import type { GameView, Snapshot } from './api';
import { getLanguage, t } from './i18n';
import { Icon, fileCount, formatDate, presetCount } from './ui';

interface Props {
  game: GameView;
  snapshots: Snapshot[];
  /** Key of the operation in progress, if any. */
  busy: string | null;
  onSave: (name: string) => Promise<boolean>;
  onApply: (snap: Snapshot) => void;
  onRename: (id: string, name: string) => Promise<boolean>;
  onExport: (ids: string[]) => void;
  onDelete: (id: string) => void;
  onRemoveGame: () => void;
  /** Shows the settings folder in Explorer. */
  onOpenFolder: () => void;
}

export default function GamePanel(props: Props) {
  const { game, snapshots, busy } = props;
  const [name, setName] = useState('');
  const [renaming, setRenaming] = useState<{ id: string; text: string } | null>(null);
  const [deleting, setDeleting] = useState<string | null>(null);
  const [removing, setRemoving] = useState(false);

  const presets = snapshots.filter((s) => s.kind === 'manual');
  const backups = snapshots.filter((s) => s.kind === 'before_restore');
  const custom = game.folder !== null;
  const canSave = game.files > 0 && !busy;

  const save = async () => {
    if (canSave && (await props.onSave(name))) setName('');
  };

  const rename = async () => {
    if (!renaming) return;
    if (await props.onRename(renaming.id, renaming.text)) setRenaming(null);
  };

  const row = (snap: Snapshot) => {
    const editing = renaming?.id === snap.id;
    const asking = deleting === snap.id;
    const label = snap.name ?? t('Prima del ripristino');
    return (
      <li key={snap.id} className={`snap${snap.in_use ? ' in-use' : ''}${asking ? ' asking' : ''}`}>
        <span className="node" aria-hidden="true" />
        <div className="snap-body">
          {editing ? (
            <form
              className="rename"
              onSubmit={(e) => {
                e.preventDefault();
                void rename();
              }}
            >
              <span className="field">
                <input
                  value={renaming.text}
                  maxLength={80}
                  autoFocus
                  aria-label={t('Nuovo nome')}
                  onChange={(e) => setRenaming({ id: snap.id, text: e.target.value })}
                  onKeyDown={(e) => {
                    if (e.key === 'Escape') setRenaming(null);
                  }}
                />
              </span>
              <button type="submit" disabled={!renaming.text.trim() || !!busy}>
                {t('Salva')}
              </button>
              <button type="button" className="quiet" onClick={() => setRenaming(null)}>
                {t('Annulla')}
              </button>
            </form>
          ) : (
            <div className="snap-head">
              <span className="snap-name">{label}</span>
              {snap.in_use && <span className="tag live">{t('In uso')}</span>}
            </div>
          )}
          <div className="snap-meta">
            <time dateTime={new Date(snap.created).toISOString()}>{formatDate(snap.created)}</time>
            <details>
              <summary>{fileCount(snap.files.length)}</summary>
              <ul className="paths">
                {snap.files.map((f) => (
                  <li key={`${f.root}/${f.path}`}>{f.path}</li>
                ))}
              </ul>
            </details>
          </div>
          {asking && <p className="ask">{t('Eliminare questo preset? Non si può annullare.')}</p>}
        </div>
        {!editing && (
          <div className="snap-actions">
            {asking ? (
              <>
                <button
                  type="button"
                  className="danger"
                  disabled={!!busy}
                  onClick={() => {
                    setDeleting(null);
                    props.onDelete(snap.id);
                  }}
                >
                  {t('Elimina')}
                </button>
                <button type="button" onClick={() => setDeleting(null)}>
                  {t('Annulla')}
                </button>
              </>
            ) : (
              <>
                <button
                  type="button"
                  className={snap.in_use ? undefined : 'apply'}
                  disabled={!!busy || game.running || snap.in_use}
                  title={
                    game.running
                      ? t('Chiudi {game} per applicare un preset.', { game: game.name })
                      : undefined
                  }
                  onClick={() => props.onApply(snap)}
                >
                  <Icon name="apply" />
                  {busy === `apply:${snap.id}` ? t('Applico…') : t('Applica')}
                </button>
                {snap.kind === 'manual' && (
                  <>
                    <button
                      type="button"
                      className="icon-button"
                      title={t('Rinomina')}
                      aria-label={t('Rinomina')}
                      disabled={!!busy}
                      onClick={() => setRenaming({ id: snap.id, text: snap.name ?? '' })}
                    >
                      <Icon name="rename" />
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      title={t('Esporta')}
                      aria-label={t('Esporta')}
                      disabled={!!busy}
                      onClick={() => props.onExport([snap.id])}
                    >
                      <Icon name="export" />
                    </button>
                  </>
                )}
                <button
                  type="button"
                  className="icon-button quiet"
                  title={t('Elimina')}
                  aria-label={t('Elimina')}
                  disabled={!!busy}
                  onClick={() => setDeleting(snap.id)}
                >
                  <Icon name="trash" />
                </button>
              </>
            )}
          </div>
        )}
      </li>
    );
  };

  return (
    <section className="panel" aria-labelledby="game-title">
      <h1 id="game-title" className="title">
        {game.name}
      </h1>
      <p className="lead">{custom ? t('Aggiunto da te.') : game.notes[getLanguage()]}</p>
      {game.location && (
        <p className="location">
          <span className="mono">{game.location}</span>
          <button type="button" className="quiet" onClick={props.onOpenFolder}>
            <Icon name="folder" />
            {t('Apri cartella')}
          </button>
        </p>
      )}

      <div className="readouts">
        <div className={`readout ${game.running ? 'live' : game.detected ? 'ok' : ''}`}>
          <span className="readout-label">{t('Stato')}</span>
          <span className="readout-value">
            {game.running ? t('In esecuzione') : game.detected ? t('Rilevato') : t('Non trovato')}
          </span>
        </div>
        <div className="readout">
          <span className="readout-label">{t('File')}</span>
          <span className="readout-value">{game.files}</span>
        </div>
        <div className={`readout ${custom ? '' : game.verified ? 'ok' : 'warn'}`}>
          <span className="readout-label">{t('Definizione')}</span>
          <span className="readout-value">
            {custom ? t('Scelta da te') : game.verified ? t('Collaudata') : t('Da verificare')}
          </span>
        </div>
        <div className="readout">
          <span className="readout-label">{t('Ultimo preset')}</span>
          <span className="readout-value">{game.last ? formatDate(game.last) : '—'}</span>
        </div>
      </div>

      {!game.detected ? (
        <p className="note">
          {custom
            ? t('La cartella scelta non esiste più. Rimuovi il gioco e aggiungilo di nuovo.')
            : t(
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
            void save();
          }}
        >
          <span className="field">
            <input
              value={name}
              maxLength={80}
              onChange={(e) => setName(e.target.value)}
              placeholder={t('Nome del preset, per esempio Competitivo')}
              aria-label={t('Nome del preset')}
            />
          </span>
          <button type="submit" className="primary" disabled={!canSave}>
            {busy === 'save' ? t('Salvataggio…') : t('Salva preset')}
            <Icon name="arrow" />
          </button>
        </form>
      )}

      <div className="section-head">
        <h2>{t('Preset')}</h2>
        <span className="section-count">{presetCount(presets.length)}</span>
        {presets.length > 0 && (
          <button
            type="button"
            className="quiet section-action"
            disabled={!!busy}
            onClick={() => props.onExport([])}
          >
            <Icon name="export" />
            {t('Esporta tutti')}
          </button>
        )}
      </div>
      {presets.length === 0 ? (
        <p className="empty">
          {t(
            'Nessun preset. Salva le impostazioni attuali con un nome, poi passa da un preset all’altro con un clic.',
          )}
        </p>
      ) : (
        <ol className="timeline">{presets.map(row)}</ol>
      )}

      {backups.length > 0 && (
        <details className="backups">
          <summary>
            {t('Copie automatiche')} <span className="section-count">{backups.length}</span>
          </summary>
          <p className="backups-help">
            {t(
              'Prima di ogni applicazione JLoadout salva le impostazioni che stavi usando. Restano le ultime cinque.',
            )}
          </p>
          <ol className="timeline">{backups.map(row)}</ol>
        </details>
      )}

      {custom && (
        <div className="danger-zone">
          {removing ? (
            <>
              <p className="ask">
                {t('Rimuovere {game} e i suoi preset? I file del gioco non vengono toccati.', {
                  game: game.name,
                })}
              </p>
              <button
                type="button"
                className="danger"
                disabled={!!busy}
                onClick={props.onRemoveGame}
              >
                {t('Rimuovi')}
              </button>
              <button type="button" onClick={() => setRemoving(false)}>
                {t('Annulla')}
              </button>
            </>
          ) : (
            <button type="button" className="quiet" onClick={() => setRemoving(true)}>
              <Icon name="trash" />
              {t('Rimuovi gioco')}
            </button>
          )}
        </div>
      )}
    </section>
  );
}
