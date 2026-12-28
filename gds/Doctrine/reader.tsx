import { typeRoute } from './library.js';
import Markdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import remarkMath from 'remark-math';
import rehypeKatex from 'rehype-katex';
import rehypeSlug from 'rehype-slug';

type Reading = { path: string; text: string; paths: Set<string> };

export function Reader({ path, text, paths }: Reading) {
  if (path.endsWith('.rs')) return <pre><code>{text}</code></pre>;

  return <Markdown remarkPlugins={[remarkGfm, remarkMath]}
    rehypePlugins={[rehypeSlug, [rehypeKatex, { output: 'mathml' }]]} skipHtml
    components={{
      a({ href, children }) {
        if (!href) return <>{children}</>;
        if (/^https?:\/\//i.test(href)) return <a href={href}>{children}</a>;
        if (href.startsWith('#')) return <a href={href}>{children}</a>;
        const link = new URL(href, 'http://localhost' + path);
        if (typeRoute.test(link.pathname)) return <a href={link.pathname + link.search + link.hash}>{children}</a>;
        const file = link.pathname.endsWith('/') ? link.pathname + 'README.md' : link.pathname;
        if (paths.has(file)) return <a href={file + link.hash}>{children}</a>;
        return <span title={href}>{children}</span>;
      },
      table: ({ children }) => <div className="scroll"><table>{children}</table></div>,
    }}>{text}</Markdown>;
}
