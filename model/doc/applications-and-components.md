# What should an Organon Application author decide?

Research note · Agent layer · Conceptual validity and rationale coherence

Source study and experiments at `839ce8a` · 23 December 2026

**Can I give someone a Supplier Dashboard without giving them a Supplier editor?**

They want to see where suppliers are located. They need a count, a breakdown
by city or state, and a directory. They may also need to correct an address.
That last decision changes which operations the Application should offer.
An author ought to be able to see the consequences before generating anything.

## What Studio does today

The [Studio installation](../examples/studio.ts) installs Suppliers once.
Its [declaration](../examples/studio/suppliers.ts) owns the local Component
`dashboard`. The generator gives `suppliers.dashboard` the route
`/suppliers/dashboard`. The Suppliers Controller opens it through the
`suppliers.overview` API method. [Directory](../examples/studio/app/data/directory/grammar.ts)
can derive both names from the same owner.

| What the user sees | What makes it work |
| --- | --- |
| Counts by location | The [overview operation](../examples/studio/app/data/suppliers/dashboard.ts) reads addresses through the Suppliers repository and recognizes city and state endings. |
| Supplier names that open records | The Model takes the directory route from the Suppliers Form. The [React view](../examples/studio/app/graphics/suppliers/dashboard.tsx) appends the record ID. |
| New supplier | The same React view appends `/create`. The [record Controller](../src/execution/record-controller.ts) checks for a Create Plan. |

The report needs **data**. The links additionally need **destinations and
operations**. Today the generated Suppliers module supplies both the repository
and the Form. Removing the editor as a unit takes the report's data access with it.

### Three experiments with the earlier standalone Dashboard Plugin

1. **Remove Suppliers.** In a temporary scaffold I installed both declarations
   with their matching API registrations and copied the Dashboard Model and
   React entry point. I then installed only the Dashboard and its registration.
   The installer removed the Suppliers Model and Prisma schema. Its subsequent
   source check passed. The Dashboard Model still imported the missing module.
   This tested file management only. The temporary scaffold was never built or run.
2. **Keep Suppliers and remove its Create Plan.** In an in-memory preview of
   the Studio Form, the table lost its New supplier button and the Controller
   declined the create route. The source generator still accepted both Plugins
   with the original API registry. The handwritten Dashboard link and the
   registered create method are independent of that Plan. I did not invoke a
   database write.
3. **Remove the Workbench Delete Plan.** The [record preview](../src/generator/scaffold/record.ts)
   lost the Delete action, declined the delete route and rejected a direct
   removal request before any write. One design decision governed all three.

The [installer](../src/generator/application/files.ts) answers a useful,
narrow question. Do the managed files agree with the requested output?
The first experiment shows why an author also needs to know whether the
remaining parts can work together.

## Where Organon already expresses the design

In the earlier [Business Dashboard](../examples/business-dashboard/dashboard.gdsl),
an author can read the following three decisions directly.

```gdsl
derive Totals = Customer Invoice;
derive Latest = Invoice limit 5;
derive Overview = Totals Revenue Latest;
```

The [Rust design reader](../../gds/examples/dataset_mvc/dashboard/design.rs)
recognizes a fixed set of panels. The [renderer](../../gds/examples/dataset_mvc/dashboard/render.rs)
places them in the stated order. An author can move Latest first without
knowing the controller names. The template deliberately limits what can be
chosen. This example establishes a precedent for a specific dashboard.
It leaves the general Application language open.

The TypeScript [record design](../src/sdsl/record-design.ts) gives us the
other half. A Model, its Features and its Plans determine which fields,
actions and controls a person sees. The [Agent context](../src/sdsl/record-context.ts)
can explain which Features a Plan reads or writes. That is a useful standard
for the Application as a whole.

## What other systems teach us

| Research question | Working precedent | Implication for Organon |
| --- | --- | --- |
| Can two uses share a Model? | [SAP CAP Bookshop](https://cap.cloud.sap/docs/get-started/bookshop) exposes the same Books through administration and browsing services with different operations. | A report could consume Supplier reads independently of editing. |
| How does a Plugin participate? | [Backstage](https://backstage.io/docs/frontend-system/architecture/index/) lets Plugins contribute extensions and share APIs and route references. The app resolves the links. | Name the operation or destination that a Dashboard needs. Let the Application decide what supplies it. |
| What makes a Component understandable? | [WebAssembly Component Model](https://component-model.bytecodealliance.org/design/worlds.html) describes what a component supplies and what it requires through interfaces. | Ask both questions for a Form, a report or an analysis. A route alone answers neither. |
| What belongs to generation? | [Rails](https://guides.rubyonrails.org/generators.html) distinguishes creating a project from scaffolding a resource and supports previewing file changes. | Keep creating the project, revising its generated parts and running it separately observable. |
| What belongs to execution? | [CAP service providers](https://cap.cloud.sap/docs/guides/services/served-ootb) implement recurring behavior such as search and pagination against declared models. | Identify the implementation that actually performs an operation. |

## Working distinctions to test

- **Application.** A person can explain the work it supports, which Models
  it uses, which operations it offers and how its parts work together.
  The current [Idea schema](../src/sdsl/idea.ts) records a selection for the
  generator. Twelve of [Studio's thirteen entries](../examples/studio/app/components.ts)
  are specialized Plugins whose behavior lives elsewhere.
- **Component.** Describe one reusable part by what it does, what it needs
  and how a consumer invokes it. For example, a location summary takes
  addresses and a grouping choice and returns counts and coverage. The
  Dashboard uses that result. Studio exposes the Dashboard as a Plugin.
- **Generator.** Identify which author decision controls each output. A
  record template derives MVC files. A specialized Plugin supplies its own
  Model and React implementation, and the [templates](../src/generator/template/typescript.ts)
  connect them to a route.
- **Runtime.** Trace who executes the work. Studio [parses a DataFrame script
  locally and sends collection to the Kernel](../examples/studio/app/server/plugin-api.ts).
  The current [Runtime Generator](../src/generator/template/runtime.ts) writes
  six TypeScript modules that re-export SDK code and one inventory. It
  neither starts those services nor determines which ones a Plugin needs.

## A design test before OPM

Describe two versions of the Supplier Application in terms an author can review.

| Decision | Reporting | Reporting and maintenance |
| --- | --- | --- |
| Shared Model and Logic | Supplier records and location summary | Same |
| Available work | Read the directory and compare locations | Also create, edit and delete records |
| Dashboard | Counts, coverage and a plain directory | Also links to the editor and New supplier |
| Missing dependency | Explain which report needs Supplier data | Also identify any link whose destination is unavailable |

These are proposed variants. For each, a reviewer should be able to predict
the visible actions and callable operations, then compare them with the
generated result. If the Agent has an operation the human interface omits,
the design should say why. The same test should cover a research example
such as reading a recorded DataFrame study versus collecting a new result
through the Kernel. That comparison will tell us which choices belong to
Applications generally and which belong to a particular template.
