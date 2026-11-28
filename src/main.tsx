import React from 'react';
import { createRoot } from 'react-dom/client';
import App from './App';
// Same typefaces as jessearchive.it, bundled with the app (no downloads).
import '@fontsource/manrope/latin-400.css';
import '@fontsource/manrope/latin-500.css';
import '@fontsource/manrope/latin-600.css';
import '@fontsource/manrope/latin-700.css';
import '@fontsource/ibm-plex-mono/latin-400.css';
import './style.css';
import { initLanguage, useLanguage } from './i18n';

// The window root re-renders the whole tree when the language changes.
function Root() {
  useLanguage();
  return <App />;
}

void initLanguage().finally(() => {
  const root = document.getElementById('root');
  if (!root) return;
  createRoot(root).render(
    <React.StrictMode>
      <Root />
    </React.StrictMode>,
  );
});
