//! # Packages service -- Vol. IV
//!
//! The world-package loader. Packages arrive as DATA, are validated and version-checked,
//! and are admitted or rejected -- never imported as code (Vol. IV Ch. 1, invariant 6;
//! dependency law rule 3). The loader holds the boundary the whole volume defends: the
//! engine executes rules, the package defines them (Vol. IV Ch. 1 §1.1).
//!
//! This service sits in the `services` layer: it may depend on `kernel` and on the domain
//! crates whose facts a package configures (here, `physical`) -- the first place a domain
//! implementation is wired to package data.
//!
//! [`parse_world`] reads the world-file format into a [`WorldPackage`]; [`load`] turns a
//! package into a runnable [`LoadedWorld`], enforcing the engine-version range and the
//! mandatory Physical Reality domain, and seeding initial committed state.

pub mod loader;
pub mod model;
pub mod names;
pub mod parse;
pub mod people;
pub mod validate;
pub mod version;

pub use loader::{
    economy_config, engine_version, information_config, living_config, load, minds_config,
    physical_config, resources_config, society_config, LoadError, LoadedWorld,
};
pub use model::{
    ClockRules, InformationRules, LivingRules, Manifest, MindsRules, NeedKindSpec, PhysicalRules,
    RecipeSpec, RegionSpec, SocietyRules, WorldPackage,
};
pub use names::Names;
pub use parse::{parse_world, ParseError};
pub use validate::{validate, Layer, Problem};
pub use version::{EngineReq, Version, VersionParseError};
