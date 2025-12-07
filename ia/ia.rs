use crate::k_epoch::k_epoch::KEpoch;
use crate::video::VideoController;
use crate::cpu::{self, KoshkaCPU};

use std::collections::HashMap;
use std::io::{self, Read};

pub type InvokeFunction = fn(&mut KoshkaCPU);
pub type InvokeTable = HashMap<u8, InvokeFunction>;



pub struct InvokeAction {
    number: u8,
    action: InvokeFunction,
}

pub fn writes(cpu: &mut KoshkaCPU) { // IA 1
    VideoController::disp(cpu.kadv);
}

pub fn readc(cpu: &mut KoshkaCPU) { // IA 2
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    if let Some(first_char) = input.chars().next() {
        cpu.k[10] = first_char as u8;  
    } else {
        cpu.k[10] = 0;  
    }
}

pub fn reads(cpu: &mut KoshkaCPU) { // IA 3
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    if input.ends_with('\n') {
        input.pop();
    }
    
    cpu.kadv2 = input;
}

pub fn kepoch(cpu: &mut KoshkaCPU) { // IA 4
    VideoController::disp(&format!("{:#?}", cpu.kepoch));
}

pub fn reset(cpu: &mut KoshkaCPU) { // IA 5
    cpu.reset();
}

pub fn getc(cpu: &mut KoshkaCPU) { // IA 6
    let mut input = [0; 1];
    io::stdin().read_exact(&mut input).unwrap();
    cpu.k[4] = input[0];
}

impl InvokeAction {
    pub fn new(number: u8, action: InvokeFunction) -> Self {
        Self { number, action }
    }

    
    pub fn init() -> InvokeTable {
        let mut table = HashMap::new();
        table.insert(1, writes as InvokeFunction);
        table.insert(2, readc as InvokeFunction);
        table.insert(3, reads as InvokeFunction);
        table.insert(4, kepoch as InvokeFunction);
        table.insert(5, reset as InvokeFunction);
        table.insert(6, getc as InvokeFunction);
        table
    }
    pub fn invoke(&self, cpu: &mut KoshkaCPU) {
        (self.action)(cpu);
    } 
}