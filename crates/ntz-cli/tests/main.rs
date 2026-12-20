#![allow(clippy::unwrap_used)]

mod commands;
mod completions;
mod display_output_hook;
mod editor_owned_output;
mod highlight_use;
mod last_result;
mod validate_line;

#[macro_use]
extern crate ntz_test_support;
use ntz_test_support::harness::main;
