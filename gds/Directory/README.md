# Directory · Organon Type System

Start the reader here with `tsx watch server.tsx`. It opens the saved Directory
under `~/.local/share/organon/directory` by default. [Doctrine](../Doctrine/README.md)
uses this same reader on its own fixture, independently of the standalone server.

For Agent work in this folder, run `tsx astra server` and use
[Astra’s Directory](http://127.0.0.1:13387/). Port 13387 is reserved for
Astra by convention. The command ignores `TYPE_SYSTEM_PORT` and leaves the
user’s reader on 3387 alone. Both readers use loopback and share the same
read-only Dataset by default.

Open [Schema](http://127.0.0.1:3387/) to see the fields of a type alongside
the Form of its saved Model. Open [Models](http://127.0.0.1:3387/models)
to read one shared Model table. The Form, Feature and Plan tables are shared
across the Dataset. Select a Model ID to inspect its type and follow the links. The Seed links to the Model’s Feature reference
and to the Feature’s saved FeatStruct. **Check** asks Rust whether a
FeatStruct fits the Form.

On each request, **Schema** asks the running Rust Component for its tables
and fields. An optional table such as [structures](http://127.0.0.1:3387/schemas/LogicFrame/language/structures)
has a declaration even when the Dataset omits it. The [Directory Dataset](../doc/DIRECTORY.md)
supplies registered types, **Data**, **Object** and extra columns of open tables.
After changing a Rust declaration, rebuild the addon and restart the reader.
The saved Directory can stay in place.

From the repository root on Linux, build the addon and start the server.

```sh
CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked -p gds --lib --features node
cp target/debug/libgds.so target/debug/gds.node.new
mv target/debug/gds.node.new target/debug/gds.node
node_modules/.bin/tsx gds/Directory/server.tsx
```

The server listens on loopback. Set `TYPE_SYSTEM_PORT` to change port 3387,
`ORGANON_GDS_NODE` to select an addon or `ORGANON_DIRECTORY` to select
a different Dataset folder. The default is `~/.local/share/organon/directory`.
Rust owns all writes. See the [Directory setup](../doc/DIRECTORY.md#open-the-dataset)
for initial creation and population.
