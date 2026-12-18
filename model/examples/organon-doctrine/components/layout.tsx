import type { ReactNode } from 'react';
import './globals.css';

export const metadata = { title: 'Citation counts · Organon Doctrine' };

export default function Layout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>
        <header><div className="wrap flex items-center gap-3">
          <span className="mark" aria-hidden="true" />
          <strong>Organon</strong><span className="opacity-50">/</span>Doctrine
          <span className="ml-auto text-sm text-blue-100">Knowledge Base Designer</span>
        </div></header>
        <main className="wrap">{children}</main>
      </body>
    </html>
  );
}
