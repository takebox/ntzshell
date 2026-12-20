#![doc = include_str!("../README.md")]
pub mod extra;
pub use extra::*;

#[cfg(test)]
#[macro_use]
extern crate ntz_test_support;

#[cfg(test)]
use ntz_test_support::harness::main;
