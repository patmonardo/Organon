import type { ReactNode } from 'react';
import { Navigation } from './graphics/navigation';
import { application } from './components';
import './globals.css';

export const metadata = { title: { default: application.name, template: '%s · ' + application.name } };

export default function Layout({ children }: { children: ReactNode }) {
  return <html lang="en">
    <body className="min-h-dvh bg-white font-sans text-ink antialiased md:flex">
      <aside className="md:sticky md:top-0 md:h-dvh md:w-64 md:shrink-0">
        <Navigation />
      </aside>
      <div className="@container/studio flex min-w-0 flex-1 flex-col px-5 py-7 md:p-10 lg:p-12">
        {children}
      </div>
    </body>
  </html>;
}
