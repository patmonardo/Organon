# Pinakes · From a word to a Directory path

Pinakes is a TypeScript Agent application. Its first Dataset describes
itself and its two methods. It uses all five Oculus Frames through
DirectCollect. It needs no Plugins.

## Run the example

With the workspace dependencies installed and the Logic package built,
run these commands from the repository root. Skip the build if the Kernel
executable is already available.

```sh
cargo build -p gds --bin tsjson_cli
node_modules/.bin/tsx model/examples/pinakes/server.tsx
```

## Find the method that mentions “name”

1. Open [Collect Directory](http://127.0.0.1:3387/collect?word=name).
   LogicFrame finds **name** in **Resolve a name** at UTF-8 bytes
   `[10, 14)`. Expand GraphFrame to see which application declares it.
2. Click **Resolve pinakes.resolve**. BaseFrame finds the key
   `pinakes.resolve`. MetaFrame selects the kind `Method`. The resulting
   path is `/pinakes/resolve`. Looking up the method does not invoke it.
3. Change the kind to **Plugin** and resolve again. BaseFrame still finds
   one candidate. MetaFrame selects zero. Try a missing key to see why
   Pinakes sometimes skips MetaFrame entirely.

## Read the source

| File | What to follow |
| --- | --- |
| [server.tsx](server.tsx) | Start at `operations`. The host binds the two methods to the local Kernel. |
| [entries.ts](entries.ts) | Turn declarations into names, keys, paths and parent links. |
| [collect.ts](collect.ts) | Collect the DataFrame, index display names with LogicFrame and stream ownership links with GraphFrame. |
| [corpus.tsx](corpus.tsx) | Follow a word occurrence back to its declaration. |
| [index.ts](index.ts) | Read `resolve` to see the BaseFrame query and MetaFrame selection. |

The Directory lives in memory. Each word search collects it again.
