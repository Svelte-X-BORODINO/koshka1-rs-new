#[path = "./video.rs"]
mod video;
use video::VideoController;

use std::fmt;

use crate::k_epoch::k_epoch::KEpoch;

pub struct KoshkaCPU<'a> {
    pub k: [u8; 16],
    pub kadv: &'a str,
    pub kadv2: String, // say "thanks" to IA 2 and IA 3
    pub pc: u16,
    pub memory: [u8; 131072 /* UPDATE!!! Memory is now 128KB */],
    pub stack: Vec<u16>,
    pub verbose: bool,
    pub kepoch: KEpoch,
    pub kflags: u8,
}

impl<'a> fmt::Debug for KoshkaCPU<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("KoshkaCPU")
            .field("k", &self.k)
            .field("kadv", &self.kadv)
            .field("kadv2", &self.kadv2)
            .field("pc", &self.pc)
            .field("stack", &self.stack)
            .field("kepoch", &self.kepoch)
            .finish()
    }
}

impl<'a> KoshkaCPU<'a> {
    pub fn new(verbose: bool) -> Self {
        Self {
            k: [0; 16],
            // l_cache: [0; 16384], - -_-
            stack: Vec::new(),  
            kadv: "",
            kadv2: String::new(),
            pc: 0,
            memory: [0; 131072],
            verbose: verbose,
            kepoch: KEpoch {d: 0, m: 0, y: 0}, 
            kflags: 0b00000000
                  //* CNZ-----
        }
    }

    pub fn ZF(cpu: &mut crate::cpu::KoshkaCPU) -> u8 {
        cpu.kflags & 0b00100000
    }

    pub fn NF(cpu: &mut crate::cpu::KoshkaCPU) -> u8 {
        cpu.kflags & 0b01000000
    }

    pub fn CF(cpu: &mut crate::cpu::KoshkaCPU) -> u8 {
        cpu.kflags & 0b10000000
    }

    pub fn set_ZF(cpu: &mut crate::cpu::KoshkaCPU) {
        cpu.kflags |= 0b00100000;
    }

    pub fn set_NF(cpu: &mut crate::cpu::KoshkaCPU) {
        cpu.kflags |= 0b01000000;
    }

    pub fn set_CF(cpu: &mut crate::cpu::KoshkaCPU) {
        cpu.kflags |= 0b10000000;
    }

    pub fn clear_ZF(cpu: &mut crate::cpu::KoshkaCPU) {
        cpu.kflags &= 0b11011111;
    }

    pub fn clear_NF(cpu: &mut crate::cpu::KoshkaCPU) {
        cpu.kflags &= 0b10111111;
    }

    pub fn clear_CF(cpu: &mut crate::cpu::KoshkaCPU) {
        cpu.kflags &= 0b01111111;
    }

    pub fn panic_cpu(&self, reason: impl std::fmt::Display) {
        if self.verbose {
            VideoController::dispd("Dump of registers: ");
            for i in 0..15 {
                    print!("K{}: {:02X}     ", i, self.k[i]);
                    if i == 7 || i == 15 {
                        println!();
                    }
                }
                println!();
                println!("KADV1: {}", self.kadv);
                println!("KADV2: {}", self.kadv2);
            VideoController::dispd("Dump of memory: ");
            for (i, byte) in self.memory.iter().enumerate().take(256) {
                        if i % 16 == 0 {
                            print!("\n{:04X}: ", i);
                        }
                        print!("{:02X} ", byte);
                    }
                    println!();
        }
        VideoController::disp(&format!("panic cpu#0 res={} pc={}", reason, self.pc));
        VideoController::dispd("Panic recieved. CPU halted.");
        loop {}
    }

    pub fn reset(&mut self) {
        self.k = [0; 16];
        self.stack = Vec::new();
        self.kadv = "";
        self.kadv2 = String::new();
        self.pc = 0;
        self.memory = [0; 131072];
        self.kepoch = KEpoch {d: 0, m: 0, y: 0};
        self.kflags = 0b00000000;
    }

    pub fn push(&mut self, value: u16) {
        self.stack.push(value);
    }
    
    pub fn pop(&mut self) -> Option<u16> {
        self.stack.pop()
    }

    pub fn print_state(&self) {
        println!("{:#?}", self);
    }

    pub fn kadd(&mut self, reg: u8, value: u8) {
        self.k[reg as usize] = self.k[reg as usize].wrapping_add(value);
        if reg > u8::MAX {
            Self::set_CF(self);
        }
    }

    pub fn ksub(&mut self, reg: u8, value: u8) {
        self.k[reg as usize] = self.k[reg as usize].wrapping_sub(value);
    }


    pub fn kmul(&mut self, reg: u8, value: u8) {
        self.k[reg as usize] = self.k[reg as usize].wrapping_mul(value);
    }

    pub fn kdiv(&mut self, reg: u8, value: u8) {
        if value == 0 {
            Self::panic_cpu(&self, "div_by_zero");
        }   
        self.k[reg as usize] = self.k[reg as usize].wrapping_div(value);
    }

    pub fn kcmp(&mut self, arg1: u8, arg2: u8) {
        if arg1 == arg2 {
            Self::set_ZF(self);
        } else {
            Self::clear_ZF(self);
        }
    }
    
    pub fn kcall(&mut self, addr: u16) {
        self.push(self.pc.wrapping_add(3));
        self.pc = addr;
    }   

    pub fn kret(&mut self) {
        let addr = self.pop().unwrap();
        self.pc = addr;
    }
    pub fn read(&self, addr: u8) -> u8 {
        self.memory[addr as usize]
    } 

    pub fn write(&mut self, addr: u8, value: u8) {
        self.memory[addr as usize] = value;
    }
}