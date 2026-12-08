#![forbid(unsafe_code)]
//! SigmaOS-sovereign — Sovereign init (PID 1) and service supervisor.
//!
//! Extracted from the SigmaOS-system monolith. Contains the versioned
//! init/supervisor design suite (v52–v76 + PR snapshots) and the base
//! `sovereign_init_supervisor` implementation.
#![no_std]

#[allow(unused_imports)] // #[macro_use] is required by cfg(test) modules
#[macro_use]
extern crate alloc;

pub mod sovereign_init_and_supervisor_advancements_v63;
pub mod sovereign_init_and_supervisor_advancements_v67;
pub mod sovereign_init_supervisor;

/// Module extracted from the SigmaOS-system monolith.
pub mod abi;
