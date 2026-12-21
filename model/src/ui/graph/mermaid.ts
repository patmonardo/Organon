import { createMermaid } from '@mermaid-js/mermaid-base';
import { flowchart } from '@mermaid-js/diagram-flowchart';

// A private registry avoids modifying another application's Mermaid configuration.
const engine = createMermaid();
const ready = engine.registerPlugins([flowchart]);

export async function flowchartSvg(source: string) {
  await ready;
  const { svg } = await engine.render('relation', source);
  return svg;
}
