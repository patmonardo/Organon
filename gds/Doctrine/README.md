# Doctrine · How to use the reader

Doctrine connects the design of Organon to the Rust code and the Datasets that demonstrate it.

| Section | What you’ll find |
| --- | --- |
| [Organon](ORGANON/Oculus.md) | How the Frames and their Components fit together in Oculus |
| [Reading guide](INDEX.md#organon) | Questions, readings and a Rust example |
| [Exemplars](INDEX.md#the-exemplars-the-core-curriculum) | A question worked through one example at a time |
| [References](INDEX.md#the-references) | Definitions and Component behavior |
| [Workbench](WORKBENCH.md) | Exercises from the earlier curriculum |

## Open the reader

Run `tsx watch server.tsx` in `gds/Doctrine` and open [Doctrine](http://127.0.0.1:3388/).
Saving TypeScript or TSX restarts the server automatically. Markdown and CSS
are read on each request. Refresh the browser to see your changes.

The home page comes from the [Organon section of the index](INDEX.md#organon).

## Open a Dataset

[Open a Dataset](EXEMPLARS/dataset/000-open-a-dataset.md) brings the Rust example,
its fixture and the [Directory reader](../Directory/README.md) together.
**Run example** uses the Oculus command in `workbench.sh`. Rust creates the
fixture’s `.frame` on the first run. **Results** shows the latest run in this
server session. **Type System** reads the fixture directly through the Rust addon.
