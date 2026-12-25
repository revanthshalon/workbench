# Configuration

File: `.workbench/config.yml` in workbench root (folder holding `.workbench/`).
Holds only what files cannot say, or what user must choose.
Write projects, packages, libraries, binaries by hand. Never discovered.
Top level: `version` and `projects`. `projects` = list, one or more. Project `id` unique across workbench.
Every path relative. Absolute paths and `~` are errors.

## Example

```yaml
version: 1
projects:
  # monorepo ../platform: one project per service
  - id: billing
    path: ../platform/services/billing
    packages:
      - name: billing
        manifest: pyproject.toml
        language: python
        package_manager: uv
        binaries:
          - {name: api, entry: src/billing/main.py, framework: fastapi}
          - {name: worker, entry: src/billing/worker.py}
  - id: matcher
    path: ../platform/crates/matcher
    packages:
      - name: matcher
        manifest: Cargo.toml
        language: rust
        library: {root: src, import_name: matcher}
  - id: shared-api              # separate repo
    path: ../shared-api
    packages:
      - name: shared-api
        manifest: pyproject.toml
        language: python
        package_manager: uv
        libraries:
          - {root: src/shared_api, import_names: [shared_api]}
  - id: engine                  # Cargo workspace: one package per crate
    path: ../engine
    packages:
      - name: engine-core
        manifest: crates/engine-core/Cargo.toml
        language: rust
        library: {root: crates/engine-core/src, import_name: engine_core}
      - name: engine-cli
        manifest: crates/engine-cli/Cargo.toml
        language: rust
        binaries:
          - {name: engine, entry: crates/engine-cli/src/main.rs}
```

## project

| field | required | meaning |
|-------|----------|---------|
| id | yes | unique across workbench, kebab-case, stable |
| path | yes | relative to workbench root. never same as, or inside, another project's path. monorepo: service's folder, not repo root |
| packages | yes | at least one |

## package

| field | required | meaning |
|-------|----------|---------|
| name | yes | unique in project |
| manifest | yes | relative to project. unique in project |
| language | yes | `python` or `rust` |
| package_manager | python: yes | python: `uv`, `poetry` or `pip`. rust: none, always Cargo |
| libraries | python: no | python: list of library entries |
| binaries | python: no | python: list of binary entries |
| library | rust: no | rust: at most one library |
| binaries | rust: no | rust: list of binary entries |

## library

| field | required | meaning |
|-------|----------|---------|
| root | yes | relative to project. folder holding library source |
| import_names | python: no | python: names other packages import it by. default: read from manifest. list |
| import_name | rust: yes | rust: exactly one name other packages import it by |

## binary

| field | required | meaning |
|-------|----------|---------|
| name | yes | unique in package |
| entry | yes | relative to project. file must exist |
| framework | no | python only: `fastapi`, `django` or `vanilla`. default: `vanilla` |

## Rules

- C1. Unknown fields are errors.
- C2. `version` always `1`.
- C3. Fields must suit language. Python needs `package_manager`. Rust has none: always Cargo.
- C4. `framework` for Python binaries only.
- C5. Every path relative, uses `/`. Absolute paths and `~` are errors. Project `path` starts from workbench root. `manifest`, `root`, `entry` start from project's path.
- C6. No secrets in this file.
- C7. One manifest = one package. List each workspace member by own manifest, for Cargo and uv alike. Never list root manifest that only lists members. List root `Cargo.toml` that is also a crate as own package. Crates below it are packages of same project, since projects cannot overlap.
- C8. Only Python source parsed at first. Rust packages still get nodes.
- C9. Only project `path` may contain `..`. Manifest, library root, binary entry must stay inside their project.
- C10. Same `import_names` or `import_name` in same language across workbench is config error.
- C11. Binary name unique in its package.
- C12. Monorepo: list each service or library as own project. Do not list monorepo. Files outside every project not indexed.

## Later

Compose stacks, links, exclude, storage. TypeScript and Go toolchains.

Each entry becomes graph node. See `domain-model.md`.
