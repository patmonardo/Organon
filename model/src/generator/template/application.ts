import { relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const json = (value: object) => JSON.stringify(value, null, 2);

// A local Next project uses the same Model SDK sources as the Workbench.
export function applicationSources(directory: string, id: string) {
  const sdk = relative(directory, fileURLToPath(new URL('../../../src', import.meta.url))).replace(/\\/g, '/');
  return {
    'package.json': json({
      name: id, private: true,
      scripts: { dev: 'next dev --hostname 127.0.0.1', build: 'next build', typecheck: 'next typegen && tsc --noEmit' },
      dependencies: { next: '16.5.3', react: '19.3.1', 'react-dom': '19.3.1' },
      devDependencies: {
        typescript: '6.0.3', '@types/node': '^22', '@types/react': '^19', '@types/react-dom': '^19',
        tailwindcss: '4.3.5', '@tailwindcss/postcss': '4.3.5', '@tailwindcss/forms': '0.5.11',
      },
    }) + '\n',
    'tsconfig.json': json({
      compilerOptions: {
        target: 'ESNext', module: 'ESNext', moduleResolution: 'bundler', jsx: 'react-jsx',
        strict: true, noEmit: true, skipLibCheck: true, esModuleInterop: true,
        allowJs: true, incremental: true, lib: ['dom', 'dom.iterable', 'esnext'],
        resolveJsonModule: true, isolatedModules: true,
        types: ['node', 'next'], plugins: [{ name: 'next' }],
        paths: {
          '@/*': ['./app/*'], '@sdk/*': [sdk + '/*'],
          '@organon/logic': [sdk + '/../../logic/src/index.ts'],
          '@organon/logic/dist/*.js': [sdk + '/../../logic/src/*.ts'],
          '@organon/agent': [sdk + '/../../agent/src/index.ts'],
          '@graphics/schema/*': [sdk + '/schema/*'], '@graphics/*': [sdk + '/graphics/*'],
        },
      },
      include: ['next-env.d.ts', 'app/**/*.ts', 'app/**/*.tsx', '.next/types/**/*.ts', '.next/dev/types/**/*.ts'],
      exclude: ['node_modules'],
    }) + '\n',
    'next.config.ts': `import type { NextConfig } from 'next';

export default {
  reactStrictMode: true,
  agentRules: false,
  experimental: { agentUpgrade: false },
} satisfies NextConfig;
`,
    'postcss.config.mjs': "export default { plugins: { '@tailwindcss/postcss': {} } };\n",
    'app/globals.css': `@import "tailwindcss";
@import "../${sdk}/graphics/theme/theme.css";
@source "../${sdk}/graphics";
@plugin "@tailwindcss/forms";
`,
    'app/layout.tsx': `import type { ReactNode } from 'react';
import Link from 'next/link';
import { application } from './components';
import './globals.css';

export const metadata = { title: application.name };

export default function Layout({ children }: { children: ReactNode }) {
  return <html lang="en"><body className="mx-auto max-w-6xl p-8">
    {application.components.length > 0 && <nav className="mb-6 flex gap-5">
      {application.components.map(({ name, href }) => <Link key={href} href={href}>{name}</Link>)}
    </nav>}
    {children}
  </body></html>;
}
`,
    'app/page.tsx': `import { redirect } from 'next/navigation';
import { application } from './components';

export default function Home() {
  const routes: readonly { href: string }[] = application.components;
  if (routes.length) redirect(routes[0].href);

  return <main className="mt-12 border-t-2 border-action pt-6 text-ink">
    <h1 className="text-3xl font-semibold tracking-tight">{application.name}</h1>
    <p className="mt-2 text-slate-600">No components installed.</p>
  </main>;
}
`,
  };
}
