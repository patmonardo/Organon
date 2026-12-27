# Model examples

[Pinakes · From a word to a Directory path](pinakes/README.md) is a standalone
TypeScript example of the five Oculus Frames working together.

For the TypeScript Generator, use the [Workbench](../workbench/README.md).
Its [Idea](../workbench/idea.ts) installs Relation Study and Suppliers.
The standalone packages below are for work on the Rust generators.

Each of the three standalone Next.js packages has a local Oculus Dataset. Start with
the design. Their `app/` directories are generated and ignored by Git.
The [package map](../README.md) traces the Rust generators, TS Agent SDK
and React components.

| Example | Edit the design | Edit the implementation |
| --- | --- | --- |
| [Business Forms](business-forms/README.md) | [Contact](business-forms/contact.gdsl) | [MVC templates](../../gds/examples/dataset_mvc/templates) |
| [Business Dashboard](business-dashboard/README.md) | [Dashboard](business-dashboard/dashboard.gdsl) and the same Contact | [Dashboard templates](../../gds/examples/dataset_mvc/dashboard/templates) |
| [Organon Doctrine](organon-doctrine/README.md) | [Doctrine](organon-doctrine/doctrine.gdsl) | [Doctrine components](organon-doctrine/components) |

Edit shared React components in [Model Graphics](../src/graphics/README.md). The original
[Dashboard](../workbench/app) re-exports them and owns the business-specific
implementations. The [component map](../../gds/examples/dataset_mvc/form_target.rs)
shows which sources each Agent component installs. The [MVC language](../../gds/examples/dataset_mvc/mvc.gdsl)
governs the two business examples.

## Build the workspace

Run these from the repository root. The short forms `b`, `t` and `a`
also work with Corepack.

| Command | Scope |
| --- | --- |
| `corepack pnpm build` | Logic, Logic examples, Task, Model and the Workbench production build |
| `corepack pnpm test` | The same five packages |
| `corepack pnpm all` | Clean, install, build and test |
| `corepack pnpm check:examples` | Fresh Rust-generated apps, their tests and two production builds |

The normal build and tests use the recorded Kernel fixtures in the repository.
They require no Cargo build or installed example Dataset. Root `dev` uses
the same package selection. Direct recursive commands such as `pnpm -r build`
still enter every workspace package, including installed demos.

### Check the Rust generators

[check.sh](check.sh) builds both Cargo drivers together. It generates each
app in a temporary directory, checks the output against its Dataset, runs
the package tests and removes the temporary files. The installed demos,
their local edits and their databases stay in place.

Business Dashboard covers Contact in the production build. Business Forms
keeps the focused Contact tests and GDSL source. Doctrine gets its own
production build. Database tests run separately with `pnpm test:db` in a
business package.

Inside a package, `corepack pnpm build` still builds its installed app.
If a component is stale, use the [review workflow](#review-a-change).
The workspace check never replaces a running demo.

## Design studies

[Kośa](yoga-kosa/README.md) explores review of one Workbook claim at a time.
Its offline prototype reads the curated Karma example.

## Review a change

Run these commands inside the example package with workspace dependencies installed.

1. `corepack pnpm scaffold` creates a missing installation or checks the
   installed files against the design and local `.frame/` records. In the
   business examples it also generates the Prisma client.
2. Edit the design or component source. Run `corepack pnpm preview` and
   compare the printed candidate directory with the installed version.
3. Stop the demo and run `corepack pnpm regenerate` to install the change.
   The [shared script](scaffold.sh) checks for local edits before moving
   the old files to `$XDG_STATE_HOME/organon/scaffolds/<package>/`
   (default `~/.local/state/organon/scaffolds/<package>/`).
   Run `corepack pnpm demo` to restart.

The business packages generate `prisma/schema.prisma` and `.mvc-language/`.
Keep migrations in source control. A Prisma schema change stops automatic
replacement so the migration can be reviewed separately.

## Standalone TypeScript experiments

These run independently of the three apps. From the repository root run

```sh
corepack pnpm exec tsx --tsconfig model/examples/tsconfig.json model/examples/app-frame-preview.ts
corepack pnpm exec tsx --tsconfig model/examples/tsconfig.json model/examples/contact-referrals.ts
```

[AppFrame preview](app-frame-preview.ts) checks the Kernel's plan without
starting a job. [Contact referrals](contact-referrals.ts) runs PageRank
on synthetic links. Its optional `--record` flag refreshes the original
Dashboard's [saved result](../workbench/app/data/contact-referrals.json).
