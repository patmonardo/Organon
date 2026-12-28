# Directory · Organon Type System

Start the reader here with `tsx watch server.tsx`. It opens the saved Directory
under `~/.local/share/organon/directory` by default. [Doctrine](../Doctrine/README.md)
uses this same reader on its own fixture, independently of the standalone server.

Open [Schema](http://127.0.0.1:3387/) to see the fields of a type alongside
the Form of its saved Model. Open [Models](http://127.0.0.1:3387/models)
to read one shared Model table. The Form, Feature and Plan tables are shared
across the Dataset. Select a Model ID to inspect its type and follow the links. The Seed links to the Model’s Feature reference
and to the Feature’s saved FeatStruct. **Check** asks Rust whether a
FeatStruct fits the Form.

The TypeScript app opens one [Directory Dataset](../doc/DIRECTORY.md)
through the Rust Node addon. It reads the BaseFrame on first use and reads
Component tables on demand. Restart after editing the BaseFrame in Rust.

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
