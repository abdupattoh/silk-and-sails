//! Every test in one program, so that they share the cores instead of one
//! file waiting on another. Name a file to run only its tests:
//! `cargo test --release region::`

mod city;
mod economy;
mod folk;
mod hard;
mod hazards;
mod ledger;
mod region;
