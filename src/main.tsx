import React from 'react';
import { createRoot } from 'react-dom/client';
import App from './App';
// Typefaces bundled with the app (no downloads): Chakra Petch for titles and
// controls, JetBrains Mono for data. Body text uses Segoe UI Variable (Windows).
import '@fontsource/chakra-petch/latin-500.css';
import '@fontsource/chakra-petch/latin-600.css';
import '@fontsource/chakra-petch/latin-700.css';
import '@fontsource/jetbrains-mono/latin-400.css';
import '@fontsource/jetbrains-mono/latin-500.css';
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
