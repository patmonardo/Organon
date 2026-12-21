import { createElement } from 'react';
import { GraphicShapeSchema } from '../../schema/graphic';
import { ChartRenderer } from '../../ui/chart/renderer';
import { GraphicImage } from '../../ui/shape/graphic';

// Bind one validated declaration at the server View boundary.
export function graphicView(input: unknown) {
  const shape = GraphicShapeSchema.parse(input);
  return shape.type === 'chart'
    ? createElement(ChartRenderer, { shape })
    : createElement(GraphicImage, { shape });
}
