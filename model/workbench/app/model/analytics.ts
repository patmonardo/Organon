import { shellManual } from './shell-manual';

// A shared query language alone does not tell us which pipeline owns a guide.
export const analyticsGuides = shellManual.guides.flatMap(guide => {
  const component = shellManual.components.find(c => c.name === guide.calls[0].name);
  if (component?.namespace !== 'shell.analytics' || component.intension !== 'analytic') return [];
  return [{
    id: guide.id, title: guide.title, operator: component.operator, purpose: component.purpose,
    href: guide.href ?? '/doctrine/shell?component=' + component.name,
    manual: !guide.href,
  }];
}).sort((a, b) => Number(a.manual) - Number(b.manual));
