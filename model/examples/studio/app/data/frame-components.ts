import * as base from './baseframe/components';
import * as meta from './metaframe/components';
import * as logic from './logicframe/components';

// The Frames list and the Kernel's Component definitions open the same editors.
const links = {
  BaseFrame: base.components.map(name => ({ name, title: base.titles[name], href: base.componentHref(name) })),
  MetaFrame: meta.components.map(name => ({ name, title: meta.objects[name].title, href: meta.componentHref(name) })),
  LogicFrame: logic.components.map(name => ({ name, title: logic.titles[name], href: logic.componentHref(name) })),
};

export function componentLinks(frame: string) {
  return frame === 'BaseFrame' || frame === 'MetaFrame' || frame === 'LogicFrame' ? links[frame] : [];
}
