# Domain model

Goal: one workbench graph AI tools query. Each node except Workbench has exactly one parent. Tree by `Contains` edges.

Workbench = root node and folder, one holding `.workbench/`. Only Cargo or uv workspace called workspace.

Goal (types): wrong domain value cannot be built. Compiler rejects wrong shapes. Constructors reject wrong values.

```
Workbench                       exactly 1, the root
└── Project                     1..n
    ├── Package                 1..n, one toolchain: Python or Rust
    │   ├── Library             0..n
    │   └── Binary              0..n
    └── File                    0..n
        └── code nodes          0..n (Module, Class, Function, ...)
```

| toolchain | libraries | binaries |
|-----------|-----------|----------|
| Python | 0..n, one or more import names each | 0..n, with framework |
| Rust | 0..1, exactly one import name | 0..n, no framework |

## Nodes

| Kind | What it is | Data |
|------|------------|------|
| Workbench | root, exactly one | none |
| Project | one source root: repo, or one service or library in monorepo | id, path |
| Package | one manifest and what it builds | name, manifest, toolchain (language, plus package_manager for Python) |
| Library | code package offers to other packages | root, import names (Python: one or more; Rust: exactly one) |
| Binary | one runnable entry point of package | name, entry, framework (Python only) |
| File | one source file | path, language |
| Code nodes | parsed from file | defined later |

## Groups

Workbench nodes: Workbench, Project, Package, Library, Binary. Code nodes: File and below. Each kind in exactly one group.
Code nodes hold no language. Language is file's.

## Types

Design only. User writes code.

```rust
pub struct Workbench { pub projects: Projects }
pub struct Project { pub id: ProjectId, pub path: ProjectPath, pub packages: Packages }

pub struct Package {
    pub name: PackageName,
    pub manifest: RelPath,
    pub toolchain: Toolchain,
}

pub enum Toolchain {
    Python(PythonPackage),
    Rust(Crate),
}

pub struct PythonPackage {
    pub package_manager: PythonPackageManager, // Uv, Poetry, Pip
    pub libraries: Vec<PythonLibrary>,
    pub binaries: Binaries<PythonBinary>,
}
pub struct PythonLibrary { pub root: RelPath, pub import_names: Option<ImportNames> } // None: read from manifest
pub struct PythonBinary { pub name: BinaryName, pub entry: RelPath, pub framework: PythonFramework } // FastApi, Django, Vanilla

pub struct Crate {
    pub library: Option<RustLibrary>, // at most one
    pub binaries: Binaries<RustBinary>,
}
pub struct RustLibrary { pub root: RelPath, pub import_name: ImportName }
pub struct RustBinary { pub name: BinaryName, pub entry: RelPath }

pub struct File { pub path: RelPath, pub language: Language }
pub enum Language { Python, Rust }
```

Does not compile: two libraries in one crate; framework on Rust binary; Python binary in crate; Python package without package manager.

## What guarantees what

| Rule | Guaranteed by |
|---|---|
| Valid combination, e.g. framework with language | enum and struct shape |
| One valid value, e.g. relative path | newtype: private field, checked constructor |
| Rule across values, e.g. unique names | checked collection |
| File exists | not a type. Checked at load, files change later |

## Newtypes

| Type | Accepts |
|---|---|
| `RelPath` | relative, `/` only, not empty, no `.` or `..` parts, no `~` at start, no `\` or `:` |
| `ProjectPath` | same as `RelPath`, but may start with `..` parts. Only `Project.path` uses it |
| `ProjectId` | kebab-case |
| `PackageName`, `BinaryName`, `ImportName` | not empty |
| `ImportNames` | one or more, no duplicates |

## Checked collections

| Type | Checks |
|---|---|
| `Projects` | one or more; unique ids; no project path same as, or inside, another; import names unique per language across all projects |
| `Packages` | one or more; unique names; unique manifests |
| `Binaries` | unique names. Empty allowed |

Import names read from manifest not known when config built. Adapter reads them first, then check runs over all names, written and read. Check runs in `Projects::new`.

## Rules

- D1. Workbench has one or more projects. Multi-repo: one project per repo. Monorepo: one project per service or library. Monorepo itself not a project. Both can mix.
- D2. Project has one or more packages. Usually one. More when it holds several manifests, such as PyO3 with `pyproject.toml` and `Cargo.toml`.
- D3. Package holds toolchain, which gives main language and package manager. Project holds neither. File's own language is on File. Why: one project can hold several languages, and two binaries often share one manifest, so copies on each Binary can disagree.
- D4. Library and Binary take language from their package.
- D5. One manifest = one package. Counts per toolchain: see table under tree. Each crate of Cargo workspace is own Package, in one project or one project per crate.
- D6. Cargo or uv workspace not a node. Its root manifest is Package only when also a crate or Python package.
- D7. Binary's entry is a File in same project.
- D8. Two packages may share folder, never manifest. Example: one folder with `pyproject.toml` and `Cargo.toml`.
- D9. File sits under Project, not Package. Its package = listed package with nearest manifest folder at or above it. Same folder: package whose language matches file. No match: no package. Files outside every project not indexed.
- D10. Every path on node is relative. Project path starts from workbench root. Manifest, root, entry and File path start from project. Same graph on every machine.

## Rules for writing the types

- T1. Keep fields of newtypes and checked collections private. Put each type in own module, because Rust privacy is per module.
- T2. Constructor returns `Result` with typed error. No panic, no `unwrap`.
- T3. No `Deserialize` on domain types: would skip checks. Adapter reads YAML into plain structs, then converts through constructors.
- T4. Match on `Toolchain` without `_` arm. New language fails to compile until handled.
- T5. `Language { Python, Rust }` is plain enum for `File`. `Toolchain` gives it through `language()`.
- T6. No generics such as `Package<Python>`. Project mixes languages, so enum still needed.

## Cases

| case | result |
|------|--------|
| Monorepo: Python API and Rust crate in separate folders | 2 Projects, 1 Package each |
| Monorepo: root Cargo workspace with Python services beside crates | each crate and each service is own Project |
| Rust crate with lib and two bins | 1 Package, 1 Library, 2 Binaries |
| Cargo workspace: two lib crates and one bin crate | 3 Packages, 2 Libraries, 1 Binary |
| Root Cargo.toml that is also a crate | 1 Project, one Package per crate, root crate included |
| Python package with two import packages in different folders | 1 Package, 2 Libraries |
| PyO3 wrapper over Rust, both manifests in one folder | 1 Project, 2 Packages |
| Library in repo A used by repo B | 2 Projects, DependsOn crosses them |

## Edges

- `Contains`: tree above.
- `DependsOn`, from manifests:
  - Package -> Package: one package uses another, in same project or across projects.
  - Match manifest dependency to package, in order:
    1. Path dependency: the listed package of the same language whose manifest is in that folder.
    2. Otherwise: the listed package of the same language whose manifest has that published name.
    3. No match: external. No edge.
  - Package never depends on itself. Published name comes from manifest, not config `name`.
  - Import names show which Library of package the code uses.
- `EntryPoint`: Binary -> File.

## Later

Stacks, services, networks, topics, code node data, node ids. TypeScript and Go toolchains.

See `configuration.md` for config file that feeds these nodes.
