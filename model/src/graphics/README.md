# Model Graphics

The TypeScript Generator chooses React components from declarations.
Views in `src/generator/template` and `src/sdsl` are TypeScript. JSX and the
libraries that draw the result belong in this directory. The [Graphics entry point](index.ts)
keeps the shared Form, Table and Shape APIs available to existing callers.
Each component group lives directly under `src/graphics`. Its Zod contracts live
in [schema](../schema). The original
[Dashboard](../../workbench/app/graphics) re-exports these files through its
existing imports. The [Rust component map](../../../gds/examples/dataset_mvc/form_target.rs)
selects source files by Agent component and installs copies under each
generated app's `app/graphics`. Use [preview](../../examples/README.md#review-a-change)
to review changes before regenerating an example.

## Where to edit

| Agent component | Shared sources |
| --- | --- |
| Agent.Form | [RecordForm](form/record.tsx), [FormRenderer](form/renderer.tsx), [FieldRenderer](form/field.tsx), [theme](theme/theme.css) |
| Agent.Table | [Table base](table/base.tsx), [renderer](table/renderer.tsx), [Search](search/input.tsx), [Pagination](list/pages.tsx), [Button](button/renderer.tsx) |
| Agent.Navigation | [List selection](list/render.tsx), [items](list/items.tsx), [interactive list](list/interactive.tsx), [Link](list/link.tsx) |
| Agent.Customers | [Avatar and initials](image/renderer.tsx) |
| Agent.Overview | [Summary cards](card/summary.tsx) |

The Dashboard owns Customer image selection, business tables, Revenue,
server Form adapters and routes. Doctrine owns its [study components](../../examples/organon-doctrine/components).
The SDK also exports navigation, skeletons, text and card primitives. Each app
selects its own subset of the library.

## Generator graphics

A server View passes an input to [graphicView](../generator/template/graphic.ts).
It validates the [graphic declaration](../schema/graphic.ts) with Zod and selects
one component. The Workbench [relation study](../../workbench/app/model/relation-study.ts)
and its [generated React composition](../../workbench/app/graphics/relation-study.tsx) exercise all three cases.

| Type | Declaration besides title | Output |
| --- | --- | --- |
| `chart` | One series of labels and values | [Recharts bar chart](chart/renderer.tsx) with a client tooltip |
| `mermaid` | Flowchart source and a text description | [Mermaid flowchart](graph/mermaid.ts) |
| `math` | TeX and optional HOL source | [MathJax](math/mathjax.ts) using the base TeX package |

[GraphicImage](shape/graphic.tsx) renders diagrams and formulas on the server
and presents the SVG as an image. The author supplies the HOL and TeX together.
The sample displays both and checks the finite relation in TypeScript.
It makes no inference about the equivalence of the two expressions.

## Shapes and rendering

The [React SDSL adapters](../sdsl/react.ts) use these components to render Forms and Shapes.
Each module owns both the SDK declaration and the constraints a renderer
requires. The projection can be inspected before a React component runs.

| Module | SDK and display contracts | React consumer |
| --- | --- | --- |
| [Button](../schema/button.ts) | `ButtonShape` stores identity. `ButtonControl` binds an optional callback at runtime. | [ButtonRenderer](button/renderer.tsx) |
| [Image](../schema/image.ts) | `ImageShape` supports flexible sizing. `AvatarSchema` requires concrete pixel dimensions. | [CustomerAvatar](image/renderer.tsx) |
| [Link](../schema/link.ts) | `pageLink` projects a nested `LinkShape` into a page link. `LinkSchema` checks its destination. | [LinkRenderer](button/link.tsx) |
| [List](../schema/list.ts) | `displayList` projects an SDK list and checks distinct row IDs and links. | [ListRenderer](list/list.tsx) |
| [Form](../schema/form.ts) | `recordField` carries Feature labels and length limits into editor controls. | [RecordForm](form/record.tsx) |
| [Table](../schema/table.ts) | `TableShape` declares columns, actions, layout and state. Rows arrive separately. | [TableRenderer](table/renderer.tsx) |

Direct callers can use `renderList` and `renderLink`.
Static lists stay on the server. Search or pagination activates the client list.
For tables, [TableRenderer](table/table.tsx) accepts SDK callbacks
and `DataTable` takes a specialized `Table` instance.

See the [component tests](../../test/ui-components.test.tsx) for both List
contracts, Table callbacks, RecordForm and Avatar.

## Usage

### Via Shape Adapter

Within `@organon/model`, the adapter selects a renderer by `type`. Add this
dispatch field after validating the Button Shape with `defineButton`.

```tsx
import { defineButton } from '@/model/schema/button';
import { reactShapeAdapter } from '@/model/graphics';

const save = defineButton({ id: 'save', label: 'Save' });
const element = reactShapeAdapter.render({ type: 'button', ...save });
```

### Direct Component Usage

```tsx
import { defineButton } from '@/model/schema/button';
import { ButtonRenderer } from '@/model/graphics';

export function ContactsLink() {
  const shape = defineButton({ id: 'list', label: 'Contacts', href: '/contacts' });
  return <ButtonRenderer shape={shape} />;
}
```

The [Button tests](../../test/button.test.tsx) exercise both paths.
