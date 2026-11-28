import React from 'react';
import { createRoot } from 'react-dom/client';
import App from './App';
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
