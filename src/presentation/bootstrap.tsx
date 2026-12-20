import { StrictMode, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import './theme/global.css';

/** Monte une fenêtre ; `transparent` pour le calque et la bulle. */
export function mountWindow(app: ReactNode, options: { transparent?: boolean } = {}): void {
  const root = document.getElementById('root');
  if (root === null) throw new Error('Élément racine introuvable');
  if (options.transparent === true) {
    document.documentElement.style.background = 'transparent';
    document.body.style.background = 'transparent';
  } else {
    document.body.classList.add('bg-surface');
  }
  createRoot(root).render(<StrictMode>{app}</StrictMode>);
}
