# Model examples

| Project | Purpose |
| --- | --- |
| [Type System](type-system/README.md) | Read the Oculus Directory from its saved `.frame` through Rust. |
| [Studio](studio/README.md) | Explore the Kernel through Plugins and widgets. |

Start the Directory reader from `model/examples/type-system` with `tsx server.tsx`.
The [setup guide](type-system/README.md) covers the Rust addon and Dataset.

From the repository root, `corepack pnpm check:examples` checks Type System types and verifies Studio's generated Runtime and Plugins.

[Business Dashboard](business-dashboard/README.md) is a legacy installation.
Its generator is archived and its Contact design is absent. Keep any local
`app/` and `.frame/` together.

## Standalone studies

- [AppFrame preview](app-frame-preview.ts) inspects a plan without starting a job.
- [Contact referrals](contact-referrals.ts) runs PageRank on synthetic links.
- [HOL](hol.ts) emits a proposition and a version without its hypothesis.
