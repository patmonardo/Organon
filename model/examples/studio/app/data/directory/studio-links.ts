type Section = 'frames' | 'widgets' | 'actions';

// Both the server controller and the browser accept the original Widget bookmarks.
export function studioSection(view: unknown, section: unknown): Section | undefined {
  if (view === 'widgets') return 'widgets';
  if (view === 'studio') return section === 'actions' || section === 'widgets' ? section : 'frames';
}

export function studioHref(section: Section = 'frames') {
  return '/catalog?view=studio' + (section === 'frames' ? '' : '&section=' + section);
}

export type WidgetQuery = ReturnType<typeof widgetQuery>;

export function widgetQuery(params: Pick<URLSearchParams, 'get' | 'has'>) {
  return {
    q: params.get('q') ?? '',
    frame: params.get('frame') ?? '',
    widget: params.get('widget') ?? '',
    design: params.get('design') === '1',
    sheets: params.has('sheets'),
  };
}

export function widgetHref({ q, frame, widget, design, sheets }: Partial<WidgetQuery>) {
  const params = new URLSearchParams();
  if (q) params.set('q', q);
  if (frame) params.set('frame', frame);
  if (widget) params.set('widget', widget);
  if (design) params.set('design', '1');
  if (sheets) params.set('sheets', '1');
  return studioHref('widgets') + (params.size ? '&' + params : '');
}

export function actionSourceHref(target: string) {
  const [owner] = target.split('.');
  return { pathname: '/runtime/source', query: { file: 'model/examples/studio/app/(controller)/' + owner + '/actions.ts' } };
}
