# Model UI

Edit shared React components in [components](components/index.ts) and their
Zod contracts in [schema/graphics](../schema/graphics). The original
[Dashboard](../../workbench/app/graphics) re-exports these files through its
existing imports. The [Rust component map](../../../gds/examples/dataset_mvc/form_target.rs)
selects source files by Agent component and installs copies under each
generated app's `app/graphics`. Use [preview](../../examples/README.md#review-a-change)
to review changes before regenerating an example.

## Where to edit

| Agent component | Shared sources |
| --- | --- |
| Agent.Form | [RecordForm](components/form/record.tsx), [JSX adapter](components/adapter/jsx.tsx), [theme](components/theme/theme.css) |
| Agent.Table | [Table base](components/table/base.tsx), [adapter](components/table/adapter.tsx), [renderer](components/table/renderer.tsx), [Search](components/search/input.tsx), [Pagination](components/list/pages.tsx), [Button](components/button/renderer.tsx) |
| Agent.Navigation | [List selection](components/list/render.tsx), [items](components/list/items.tsx), [interactive list](components/list/interactive.tsx), [Link](components/list/link.tsx) |
| Agent.Customers | [Avatar and initials](components/image/renderer.tsx) |
| Agent.Overview | [Summary cards](components/card/summary.tsx) |

The Dashboard owns Customer image selection, business tables, Revenue,
server Form adapters and routes. Doctrine owns its [study components](../../examples/organon-doctrine/components).
The SDK also exports navigation, skeletons, text and card primitives. Each app
selects its own subset of the library.

## Shapes and rendering

The [UI entry point](index.tsx) exports components and [React SDSL adapters](../sdsl/react.ts).
The SDK's [List](../schema/list.ts) and [Link](../schema/link.ts) carry Form
identity and nested layouts. [ListRenderer](components/list/list.tsx) and
[LinkRenderer](components/button/link.tsx) translate them for the flat
Dashboard contracts. Direct callers can use `renderList` and `renderLink`.
Static lists stay on the server. Search or pagination activates the client list.
For tables, [TableRenderer](components/table/table.tsx) accepts SDK callbacks
and `DataTable` takes a specialized `Table` instance.

See the [component tests](../../test/ui-components.test.tsx) for both List
contracts, Table callbacks, RecordForm and Avatar.

## Usage

### Via Shape Adapter

Within `@organon/model`, the adapter selects a renderer by `type`. Add this
dispatch field after validating the Button Shape with `defineButton`.

```tsx
import { defineButton } from '@/model/schema/button';
import { reactShapeAdapter } from '@/model/ui';

const save = defineButton({ id: 'save', label: 'Save' });
const element = reactShapeAdapter.render({ type: 'button', ...save });
```

### Direct Component Usage

```tsx
import { defineButton } from '@/model/schema/button';
import { ButtonRenderer } from '@/model/ui';

export function ContactsLink() {
  const shape = defineButton({ id: 'list', label: 'Contacts', href: '/contacts' });
  return <ButtonRenderer shape={shape} />;
}
```

The [Button tests](../../test/button.test.tsx) exercise both paths.
