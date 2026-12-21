import { createElement } from 'react';
import { graphicView } from '../../../src/generator/template/graphic';
import { RelationDisplay } from '@graphics/study/relation';
import type { relationStudy } from '@model/relation-study';

export function relationView(study: ReturnType<typeof relationStudy>) {
  return createElement(RelationDisplay, { study, graphics: study.graphics.map(graphicView) });
}
