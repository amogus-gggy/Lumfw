#![no_std]

use core::{arch::asm, marker::PhantomData};

const SELECTOR: u16 = 0x510;
const DATA: u16 = 0x511;
const FILE_DIRECTORY: u16 = 0x0019;

pub struct Firmware {
    _exclusive: PhantomData<*mut ()>,
}

impl Firmware {
    /// # Safety
    ///
    /// Call only from privileged x86 code with exclusive access to fw_cfg.
    pub unsafe fn probe() -> Option<Self> {
        let mut fw = Self {
            _exclusive: PhantomData,
        };
        fw.select(0);
        let mut signature = [0; 4];
        fw.read(&mut signature);
        (signature == *b"QEMU").then_some(fw)
    }

    pub fn file(&mut self, name: &[u8]) -> Option<File<'_>> {
        if name.len() >= 56 {
            return None;
        }

        self.select(FILE_DIRECTORY);
        let mut count = [0; 4];
        self.read(&mut count);
        let count = u32::from_be_bytes(count);
        if count > 4096 {
            return None;
        }

        for _ in 0..count {
            let mut record = [0; 64];
            self.read(&mut record);
            if record[8..8 + name.len()] == *name && record[8 + name.len()] == 0 {
                let key = u16::from_be_bytes([record[4], record[5]]);
                let size = u32::from_be_bytes([record[0], record[1], record[2], record[3]]);
                self.select(key);
                return Some(File {
                    firmware: self,
                    remaining: size,
                });
            }
        }
        None
    }

    fn select(&mut self, key: u16) {
        unsafe {
            asm!("out dx, ax", in("dx") SELECTOR, in("ax") key, options(nomem, nostack, preserves_flags))
        };
    }

    fn read(&mut self, output: &mut [u8]) {
        if output.is_empty() {
            return;
        }
        unsafe {
            asm!(
                "cld",
                "rep insb",
                in("dx") DATA,
                inout("rdi") output.as_mut_ptr() => _,
                inout("rcx") output.len() => _,
                options(nostack),
            );
        }
    }
}

pub struct File<'a> {
    firmware: &'a mut Firmware,
    remaining: u32,
}

impl File<'_> {
    pub fn remaining(&self) -> u32 {
        self.remaining
    }

    pub fn read_exact(&mut self, output: &mut [u8]) -> bool {
        if output.len() > self.remaining as usize {
            return false;
        }
        self.firmware.read(output);
        self.remaining -= output.len() as u32;
        true
    }
}
