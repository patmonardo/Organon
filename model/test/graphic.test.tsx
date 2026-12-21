import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { graphicView } from '../src/generator/template/graphic';
import { GraphicShapeSchema } from '../src/schema/graphic';
import { GraphicImage } from '../src/ui/shape/graphic';
import { ChartRenderer } from '../src/ui/chart/renderer';
import { relationStudy } from '../workbench/app/model/relation-study';

describe('Generator graphical components', () => {
  it('derives the graph, counts and witnesses from the same relation', () => {
    const open = relationStudy(false);
    const closed = relationStudy(true);
    expect(open.failures.map(({ x, y, z }) => x + y + z)).toEqual(['ABC', 'ADC']);
    expect(closed.failures).toHaveLength(0);
    expect(closed.paths).toHaveLength(2);
    expect(closed.graphics[0].source).toContain('A(( A )) --> C(( C ))');
    expect(open.graphics[1].series.map(p => p.value)).toEqual([2, 1, 0, 1]);
    expect(closed.graphics[1].series.map(p => p.value)).toEqual([3, 1, 0, 1]);
    expect(open.graphics[2]).toEqual(closed.graphics[2]);
  });

  it('rejects malformed data before selecting a renderer', () => {
    const [graph, chart, formula] = relationStudy(false).graphics;
    expect(() => graphicView({ ...chart, series: [{ label: 'A', value: Infinity }] })).toThrow();
    expect(() => graphicView({ ...graph, source: '<svg />' })).toThrow();
    expect(() => graphicView({ ...formula, tex: '  ' })).toThrow();
    expect(graphicView(chart).type).toBe(ChartRenderer);
    expect(graphicView(graph).type).toBe(GraphicImage);
    expect(graphicView(formula).type).toBe(GraphicImage);
  });

  it('renders actual Mermaid and MathJax output as isolated SVG images', async () => {
    const [graph, , formula] = relationStudy(false).graphics;
    for (const shape of [graph, formula]) {
      const markup = renderToStaticMarkup(await GraphicImage({ shape }));
      expect(markup).toContain('data:image/svg+xml');
      const output = decodeURIComponent(markup);
      expect(output).toContain(shape.type === 'mermaid' ? 'mermaid-flowchart' : 'data-mml-node');
      expect(output).toContain('<path');
    }
  });

  it('shows a readable error for invalid notation', async () => {
    const shape = GraphicShapeSchema.parse({ type: 'math', title: 'Formula', tex: '\\doesNotExist' });
    if (shape.type !== 'math') throw new Error('Expected a formula');
    expect(renderToStaticMarkup(await GraphicImage({ shape }))).toContain('role="alert"');
  });
});
