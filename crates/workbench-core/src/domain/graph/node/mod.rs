//! Node Model

#![allow(missing_docs)]

use crate::domain::graph::relpath::RelPath;

#[cfg(test)]
mod test;

#[derive(Debug)]
pub struct Workbench {
    pub projects: Vec<Project>,
}

#[derive(Debug)]
pub struct Project {
    pub id: String,
    pub path: RelPath,
    pub packages: Vec<Package>,
}

#[derive(Debug)]
pub struct Package {
    pub name: String,
    pub manifest: RelPath,
    pub toolchain: Toolchain,
}

#[derive(Debug)]
pub enum Toolchain {
    Python(PythonPackage),
    Rust(RustPackage),
}

#[derive(Debug)]
pub enum RustPackage {
    Crate(Crate),
    Workspace(Vec<Member>), // TODO: rename to members later
}

#[derive(Debug)]
pub struct Member {
    pub manifest: RelPath,
    pub targets: Crate,
}

#[derive(Debug)]
pub struct Crate {
    pub library: Option<RustLibrary>,
    pub binaries: Vec<RustBinary>,
}

#[derive(Debug)]
pub struct RustLibrary {
    pub root: RelPath,
    pub import_names: Vec<String>,
}

#[derive(Debug)]
pub struct RustBinary {
    pub name: String,
    pub entry: RelPath,
}

#[derive(Debug)]
pub struct PythonPackage {
    pub package_manager: PythonPackageManager,
    pub libraries: Vec<PythonLibrary>,
    pub binaries: Vec<PythonBinary>,
}

#[derive(Debug)]
pub struct PythonLibrary {
    pub root: RelPath,
    pub import_names: Vec<String>,
}

#[derive(Debug)]
pub struct PythonBinary {
    pub name: String,
    pub entry: RelPath,
    pub framework: PythonFramework,
}

#[derive(Debug)]
pub enum PythonFramework {
    FastApi,
    Django,
    Vanilla,
}

#[derive(Debug)]
pub enum Language {
    Rust,
    Python {
        package_manager: PythonPackageManager,
        manifest: RelPath,
    },
}

#[derive(Debug)]
pub enum PythonPackageManager {
    Pip,
    Uv,
    Poetry,
}
