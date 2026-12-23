# Organon Platform Manager

**Design proposal · Agent layer · Conceptual validity and rationale coherence**

OPM gives developers one way to manage Organon Applications. Its first job
is to answer three questions about Studio and Workbench. What is installed?
Where do I change it? Does the generated source agree with the declaration?

## What OPM manages

| Object | What defines it |
| --- | --- |
| Application | An [Application Idea](src/sdsl/idea.ts) gives it an identity and declares its Components. |
| Component | A declaration specifies its kind, route and behavior. Its kind determines which files the Generator supplies and which the Application owns. |
| Runtime | The [Runtime Generator](src/generator/application/runtime.ts) supplies the SDK modules an Application can install locally. |

[Studio](examples/studio.ts) and [Workbench](workbench/generate.ts) already
call the same [Application Generator](src/generator/application/idea.ts).
OPM brings those operations together behind a CLI. The Application keeps
its Idea and generation options. The Generator keeps the rules for producing
and checking files. OPM explains the results to the developer.

## First milestone — inspect and check

Both operations are read-only. These commands describe the proposed interface.

| Command | Result |
| --- | --- |
| `opm inspect studio` | List the declared Components, their routes and the Runtime selection. |
| `opm inspect studio catalog` | Trace the Catalog Plugin from its declaration to its source files and show who owns each file. |
| `opm inspect workbench suppliers` | Trace the Suppliers Component back to the [Workbench Idea](workbench/idea.ts). |
| `opm check studio` or `opm check workbench` | Run the Application's existing Generator checks and identify any files that need attention. |

For example, Studio declares [Catalog](examples/studio/catalog.ts) as a
specialized Plugin at `/catalog`. A developer changing its presentation
needs to know where an edit will survive regeneration.

| Source in Studio | Owner | Responsibility |
| --- | --- | --- |
| [Model](examples/studio/app/model/catalog.ts) | Application | Load the Form Catalog. |
| [Graphics](examples/studio/app/graphics/catalog/index.tsx) | Application | Render the Catalog controls and entries. |
| [View](examples/studio/app/view/catalog.ts) | Generator | Pass the Model and route to Graphics. |
| [Controller](examples/studio/app/controller/catalog.ts) | Generator | Load the Model and invoke the View. |

**Done when** a developer can trace a Component in either Application,
distinguish declared files from files present on disk, and identify a
missing, stale or locally edited generated file without changing the checkout.
A successful check establishes source consistency. Running the Application
and testing its behavior remain separate checks.

## What can follow

1. **Configure** the existing Application Idea.
2. **Generate** the corresponding changes through the Model Generator.
3. **Create** a new Application once the existing ones can be managed.

The first milestone needs no separate package registry, second manifest,
web server or handwritten OPM View. Studio already has a Form-rooted Catalog
Plugin. If graphical management becomes useful, Studio can host a Plugin
that calls the same operations as the CLI.
