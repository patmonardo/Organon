import { createElement } from 'react';
import { buildWorkbench } from '../../../src/generator/scaffold/workbench';
import { workbenchDesign, type Workbench } from '@model/workbench';
import { SessionStatus } from '@graphics/workbench/workbench-status';
import { ReturnStudy } from '@graphics/workbench/return-study';
import { Explore, BusinessDemo } from '@graphics/workbench/links';
import { MetaFrameStudies } from '@graphics/workbench/metaframe-studies';
import { GraphStudy } from '@graphics/workbench/referrals';

export const { View: WorkbenchView } = buildWorkbench<Workbench>(workbenchDesign, {
  SessionStatus: () => createElement(SessionStatus),
  ReturnStudy: ({ model }) => createElement(ReturnStudy, { study: model.study }),
  Explore: ({ model }) => createElement(Explore, { catalog: model.catalog }),
  MetaFrameStudies,
  GraphStudy: ({ model }) => createElement(GraphStudy, { graph: model.graph, reading: model.reading }),
  BusinessDemo,
});
