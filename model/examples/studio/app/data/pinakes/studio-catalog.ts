import { application } from '../../components';
import { summaries } from './code-map';
import { widgetCatalog, type WidgetCatalogModel } from './widget-catalog';

type Widget = WidgetCatalogModel['widgets'][number];
type Binding = { id: Widget['id']; name: Widget['name']; event: string };

export async function studioCatalog(repo: Parameters<typeof widgetCatalog>[0]) {
  const { widgets } = await widgetCatalog(repo);
  const frames = application.components.flatMap(p => 'section' in p && p.section === 'Design'
    ? [{ id: p.id, name: p.name, href: p.href, summary: summaries[p.id] }]
    : []);
  const actions = new Map<string, Binding[]>();
  for (const { id, name, controller } of widgets) {
    for (const { event, target } of controller) {
      if (target === 'local') continue;
      const bindings = actions.get(target) ?? [];
      bindings.push({ id, name, event });
      actions.set(target, bindings);
    }
  }
  return { frames, widgets, serverActions: Array.from(actions, ([target, bindings]) => ({ target, bindings })) };
}

export type StudioCatalogModel = Awaited<ReturnType<typeof studioCatalog>>;
