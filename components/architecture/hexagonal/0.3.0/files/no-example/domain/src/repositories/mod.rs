//! Repository contracts: driven ports that store and
//! retrieve domain objects, one trait per file with its
//! port-contract error in a sibling file. Methods are plain
//! functions returning [`crate::BoxFuture`]; `find_*` returns
//! `Option` for absence, `NotFound` is for must-exist writes.
//!
//! Empty until your first repository contract lands here.
