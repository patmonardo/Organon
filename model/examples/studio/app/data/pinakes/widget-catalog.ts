import { application } from '../../components';
import { widgets } from './widgets';
import { locate, type workspace } from '../../server/source';

export async function widgetCatalog(repo: Awaited<ReturnType<typeof workspace>> | null) {
  const files = new Map<string, Promise<string | null>>();
  const entries = await Promise.all(widgets.map(async widget => {
    const owner = application.components.find(p => p.id === widget.owner)!;
    const file = 'model/examples/studio/app/graphics/' + owner.id + '/' + widget.view.file + '.tsx';
    if (repo && !files.has(file)) files.set(file, repo.read(file));
    const source = await files.get(file) ?? null;
    const anchor = 'function ' + widget.view.component;
    const line = locate(source, anchor + '(')?.line ?? locate(source, anchor + '<')?.line;
    const family = owner.id === 'catalog' ? 'Studio' : owner.name;
    return { ...widget, file, line, family, plugin: owner.name, href: owner.href + (widget.query ? '?' + widget.query : '') };
  }));
  return { widgets: entries };
}

export type WidgetCatalogModel = Awaited<ReturnType<typeof widgetCatalog>>;
