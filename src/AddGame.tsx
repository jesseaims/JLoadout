import { useState } from 'react';
import { api } from './api';
import { t, translateMessage } from './i18n';
import { Icon } from './ui';

interface Props {
  onAdded: (id: string, name: string) => void;
  onCancel: () => void;
  onError: (text: string) => void;
}

/* A game JLoadout does not know: the user points it at the settings folder. */
export default function AddGame({ onAdded, onCancel, onError }: Props) {
  const [name, setName] = useState('');
  const [folder, setFolder] = useState('');
  const [include, setInclude] = useState('');
  const [process, setProcess] = useState('');
  const [busy, setBusy] = useState(false);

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

  return (
    <section className="panel" aria-labelledby="add-title">
      <h1 id="add-title" className="title">
        {t('Aggiungi un gioco')}
      </h1>
      <p className="lead">
        {t(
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
              autoFocus
            />
          </span>
        </label>

        <div className="row">
          <span className="row-label">{t('Cartella delle impostazioni')}</span>
          <span className="pick">
            <span className={`pick-value${folder ? '' : ' empty'}`}>
              {folder || t('Nessuna cartella scelta')}
            </span>
            <button type="button" onClick={() => void pick('folder')}>
              <Icon name="folder" />
              {t('Scegli cartella…')}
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
        </div>
      </form>
    </section>
  );
}
