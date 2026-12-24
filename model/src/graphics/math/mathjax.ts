import { mathjax } from '@mathjax/src/js/mathjax.js';
import { TeX } from '@mathjax/src/js/input/tex.js';
import { SVG } from '@mathjax/src/js/output/svg.js';
import { liteAdaptor } from '@mathjax/src/js/adaptors/liteAdaptor.js';
import { RegisterHTMLHandler } from '@mathjax/src/js/handlers/html.js';

const adaptor = liteAdaptor();
RegisterHTMLHandler(adaptor);

export function formulaSvg(tex: string) {
  // Each declaration has its own macro scope. Use the local base package only.
  const document = mathjax.document('', {
    InputJax: new TeX({ packages: ['base'] }),
    OutputJax: new SVG({ fontCache: 'none' }),
  });
  const result = document.convert(tex, { display: true });
  const svg = adaptor.tags(result, 'svg')[0];
  if (!svg || adaptor.tags(result, 'g').some(node => adaptor.getAttribute(node, 'data-mml-node') === 'merror')) {
    throw new Error('Invalid TeX expression');
  }
  return adaptor.outerHTML(svg);
}
