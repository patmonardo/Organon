import type { MathShape, MermaidShape } from '../../schema/graphic';

// Render diagrams and math as isolated images. The generated SVG never becomes page markup.
export async function GraphicImage({ shape }: { shape: MermaidShape | MathShape }) {
  const graph = shape.type === 'mermaid';
  try {
    const svg = graph
      ? await (await import('../graph/mermaid')).flowchartSvg(shape.source)
      : (await import('../math/mathjax')).formulaSvg(shape.tex);
    return <div className={graph ? 'flex h-52 items-center justify-center' : 'py-3'}>
      <img src={'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg)}
        alt={graph ? shape.description : shape.hol ?? shape.tex}
        className={graph ? 'max-h-full w-full object-contain' : 'mx-auto h-8 max-w-full object-contain'} />
    </div>;
  } catch {
    return <p role="alert" className="text-sm text-danger">
      Could not render {shape.title}. Check the {graph ? 'Mermaid flowchart' : 'TeX'} declaration.
    </p>;
  }
}
