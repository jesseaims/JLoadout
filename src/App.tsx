import { GAMES } from './games';
import { LANGUAGES, getLanguage, isLang, setLanguage, t } from './i18n';

export default function App() {
  const lang = getLanguage();
  return (
    <div className="app">
      <header className="top">
        <div>
          <h1>Jesse's Loadout</h1>
          <p className="subtitle">{t('Salva e ripristina le impostazioni dei tuoi giochi.')}</p>
        </div>
        <label className="language">
          <span>{t('Lingua')}</span>
          <select
            value={lang}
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
      </header>

      <main>
        <h2>{t('Giochi previsti')}</h2>
        <p className="hint">
          {t(
            'Anteprima: rilevamento, snapshot e ripristino arrivano con la prossima versione. Nessuna cartella dei giochi viene letta.',
          )}
        </p>
        <ul className="games">
          {GAMES.map((game) => (
            <li key={game.id}>
              <div className="game-head">
                <strong>{game.name}</strong>
                {!game.verified && <span className="badge">{t('Da verificare')}</span>}
              </div>
              <p>{game.notes[lang]}</p>
            </li>
          ))}
        </ul>
      </main>
    </div>
  );
}
