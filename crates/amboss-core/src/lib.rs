// SPDX-License-Identifier: AGPL-3.0-or-later
//! Hardened skill model: parsing, linting, contract checks and the `harden` transformation.

pub mod agent;
pub mod command;
pub mod consent;
pub mod glob;
pub mod harden;
pub mod lint;
pub mod policy;
pub mod skill;

/// Contract version this crate reads and writes (`hardened.version` in SKILL.md).
pub const CONTRACT_VERSION: &str = "0.6.0";

/// JSON Schema of the manifest (the `hardened` frontmatter), from `contract/<version>/`.
pub const SCHEMA: &str = include_str!("../../../contract/0.6.0/hardened-skill.schema.json");
