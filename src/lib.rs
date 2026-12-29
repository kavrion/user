//! kernel-user: native KNA-1 userland runtime, init, shell and compositor.
//!
//! This crate is the minimal Kavrion Native ABI 1 (KNA-1) userland. It depends
//! only on the neutral `kavrion-abi` contract and issues neutral KNA-1
//! syscalls; it never links `abi-linux` or Linux syscall code. The optional
//! Linux userspace runtime moved to `abi_linux::user_runtime` behind the
//! `user-runtime` feature of the `abi-linux` crate.
//!
//! The crate is `no_std` outside tests. The only `unsafe` lives in [`rt`], in
//! the neutral syscall instruction wrappers; every other module is safe Rust.
#![cfg_attr(not(test), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]

extern crate alloc;

pub mod compositor;
pub mod init;
pub mod io;
pub mod rt;
pub mod sh;
