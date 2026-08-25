/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

#![cfg(target_arch = "aarch64")]

use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct touchHLE_DynarmicA64Context {
    pub regs: [u64; 32],
    pub pc: u64,
    pub sp: u64,
    pub pstate: u32,
    pub fpsr: u32,
    pub fpcr: u32,
}

impl Default for touchHLE_DynarmicA64Context {
    fn default() -> Self {
        Self {
            regs: [0; 32],
            pc: 0,
            sp: 0,
            pstate: 0,
            fpsr: 0,
            fpcr: 0,
        }
    }
}

impl touchHLE_DynarmicA64Context {
    pub fn new() -> Self {
        Self::default()
    }
}

type VAddr = u32;

extern "C" {
    fn touchHLE_cpu_read_memory_64(
        mem: *mut c_void,
        address: VAddr,
        data: *mut u8,
        size: usize,
    ) -> bool;
}
