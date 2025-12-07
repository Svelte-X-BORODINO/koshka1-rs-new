#[path = "./isa.rs"]
mod isa;

use isa::Instruction;

use crate::{ia::ia::InvokeTable, video::VideoController, cpu::KoshkaCPU};

pub struct KRSAssembler;

use std::fs;

impl KRSAssembler {
    pub fn exec(cpu: &mut crate::cpu::KoshkaCPU, verbose: bool, ia: &InvokeTable) {
        let opcode = cpu.memory[cpu.pc as usize]; 
        verbose.then(|| println!("PC is: ${:X} (#{:X})", cpu.pc, cpu.memory[cpu.pc as usize]));
        
        let inst = match opcode {
            0x00 => {
                Instruction::Nop(cpu);
                1
            },
            0x01 => {
                let reg = cpu.memory[cpu.pc as usize + 1];
                let value = cpu.memory[cpu.pc as usize + 2];
                Instruction::Mov(cpu, reg, value);
                3
            },
            0xA1 => {
                let reg1 = cpu.memory[cpu.pc as usize + 1];
                let reg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::MovRR(cpu, reg1, reg2);
                3
            },
            0x02 => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::Add(cpu, arg1, arg2);
                3
            },
            0xA2 => {               
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::AddRR(cpu, arg1, arg2);
                3
            },
            0xB2 => {
                let reg = cpu.memory[cpu.pc as usize + 1];
                let value = cpu.memory[cpu.pc as usize + 2];
                Instruction::AddRI(cpu, reg, value);
                3 
            },
            0x03 => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::Sub(cpu, arg1, arg2);
                3
            },
            0xA3 => {
                let reg1 = cpu.memory[cpu.pc as usize + 1];
                let reg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::SubRR(cpu, reg1, reg2);
                3
            },
            0xB3 => {
                let reg = cpu.memory[cpu.pc as usize + 1];
                let value = cpu.memory[cpu.pc as usize + 2];
                Instruction::SubRI(cpu, reg, value);
                3
            },
            0x04 => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::Mul(cpu, arg1, arg2);
                3
            },
            0xA4 => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::MulRR(cpu, arg1, arg2);
                3
            },
            0xB4 => {
                let reg = cpu.memory[cpu.pc as usize + 1];
                let value = cpu.memory[cpu.pc as usize + 2];
                Instruction::MulRI(cpu, reg, value);
                3
            },
            0x05 => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::Div(cpu, arg1, arg2);
                3
            },
            0xA5 => {
                let reg1 = cpu.memory[cpu.pc as usize + 1];
                let reg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::DivRR(cpu, reg1, reg2);
                3
            },
            0xB5 => {
                let reg = cpu.memory[cpu.pc as usize + 1];
                let value = cpu.memory[cpu.pc as usize + 2];
                Instruction::DivRI(cpu, reg, value);
                3
            },
            0x10 => {
                let arg_low = cpu.memory[cpu.pc as usize + 1] as u16;
                let arg_high = cpu.memory[cpu.pc as usize + 2] as u16;
                let arg = arg_high << 8 | arg_low;
                if verbose {
                    VideoController::dispd(&format!("PC before: {:04X}", cpu.pc));
                    Instruction::Goto(cpu, arg);
                    VideoController::dispd(&format!("Arg Low: {:02X}, Arg High: {:02X}", arg_low, arg_high));
                    VideoController::dispd(&format!("Calculated address: {:04X}", arg));
                } else {
                    Instruction::Goto(cpu, arg);
                }
                0
            },
            0x1A => {
                let arg_low = cpu.memory[cpu.pc as usize + 1] as u16;
                let arg_high = cpu.memory[cpu.pc as usize + 2] as u16;
                let arg = arg_high << 8 | arg_low;
                if verbose {
                    VideoController::dispd(&format!("PC before: {:04X}", cpu.pc));
                    Instruction::Gnz(cpu, arg);
                    VideoController::dispd(&format!("Arg Low: {:02X}, Arg High: {:02X}", arg_low, arg_high));
                    VideoController::dispd(&format!("Calculated address: {:04X}", arg));
                } else {
                    Instruction::Gnz(cpu, arg);
                }
                2
            },
            0x2A => {
                let arg_low = cpu.memory[cpu.pc as usize + 1] as u16;
                let arg_high = cpu.memory[cpu.pc as usize + 2] as u16;
                let arg = arg_high << 8 | arg_low;
                if verbose {
                    VideoController::dispd(&format!("PC before: {:04X}", cpu.pc));
                    Instruction::Gz(cpu, arg);
                    VideoController::dispd(&format!("Arg Low: {:02X}, Arg High: {:02X}", arg_low, arg_high));
                    VideoController::dispd(&format!("Calculated address: {:04X}", arg));
                } else {
                    Instruction::Gz(cpu, arg);
                }
                2
            }
            0x11 => {
                Instruction::Regr(cpu);
                1
            },
            0x12 => { // не работает(без не)
                let arg_low = cpu.memory[cpu.pc as usize + 1] as u16;
                let arg_high = cpu.memory[cpu.pc as usize + 2] as u16;
                let arg = arg_high << 8 | arg_low; 
                cpu.kcall(arg);
                0
            },
            0x13 => { // не работает(без не)
                cpu.kret();
                0
            },
            0x0A => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                Instruction::Inc(cpu, arg1);
                2
            },
            0x0B => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                Instruction::Dec(cpu, arg1);
                2
            },
            0x0C => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::And(cpu, arg1, arg2);
                3
            },
            0xAC => {
                let reg1 = cpu.memory[cpu.pc as usize + 1];
                let reg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::AndRR(cpu, reg1, reg2);
                3
            },
            0x0D => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::Or(cpu, arg1, arg2);
                3
            },
            0xAD => {
                let reg1 = cpu.memory[cpu.pc as usize + 1];
                let reg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::OrRR(cpu, reg1, reg2);
                3
            },
            0x0E => {
                let arg = cpu.memory[cpu.pc as usize + 1];
                Instruction::Hb(cpu, arg);
                2
            },
            0xAE => {
                let arg = cpu.memory[cpu.pc as usize + 1];
                Instruction::HbR(cpu, arg);
                2
            } 
            0x0F => {
                let arg = cpu.memory[cpu.pc as usize + 1];
                Instruction::Lb(cpu, arg);
                2
            },
            0xAF => {
                let arg = cpu.memory[cpu.pc as usize + 1];
                Instruction::LbR(cpu, arg);
                2
            },
            0x1F => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::Cmp(cpu, arg1, arg2);
                3
            },
            0x1E => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::CmpRR(cpu, arg1, arg2);
                3
            },
            0x2E => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::CmpRI(cpu, arg1, arg2);
                3
            },
            0x2F => {
                let arg = cpu.memory[cpu.pc as usize + 1];
                Instruction::Push(cpu, arg as u16);
                2
            },
            0x3F => {
                let arg = cpu.memory[cpu.pc as usize + 1];
                Instruction::Pop(cpu, arg);
                2
            },
            0x4F => {
                let arg1 = cpu.memory[cpu.pc as usize + 1];
                let arg2 = cpu.memory[cpu.pc as usize + 2];
                Instruction::Load(cpu, arg1, arg2);
                3
            },
            0xF0 => {
                let arg = cpu.memory[cpu.pc as usize + 1];
                if let Some(func) = ia.get(&arg) {
                    func(cpu);
                }
                2
            },
            0xFF => {
                Instruction::Hlt(cpu);
            },
            _ => { 
                cpu.panic_cpu("illegal_inst"); 
                0
            }
        };
        verbose.then(|| println!("PC is: ${}", cpu.pc));
        if inst > 0 { 
            cpu.pc = cpu.pc.wrapping_add(inst as u16);
        }
    }

    // pub fn load(cpu: &mut crate::cpu::KoshkaCPU, prog: Vec<u8>) {
    //     for (i, byte) in prog.iter().enumerate() {
    //         cpu.memory[i] = *byte;
    //     }
    //     println!("Data loaded:");
    //     for i in 0..prog.len() {
    //         println!("{:04X}: {:02X}", i, cpu.memory[i]);
    //     }
    //     cpu.pc = 0;
    // }    
    // DEPRECATED

    pub fn load_from_bin(cpu: &mut crate::cpu::KoshkaCPU, filename: &str) -> Result<(), String> {
        let bytes = fs::read(filename)
            .map_err(|e| format!("Failed to read {}: {}", filename, e))?;
            
        if bytes.len() > cpu.memory.len() {
            return Err("Program too large for memory!".to_string());
        }
        
        for (i, &byte) in bytes.iter().enumerate() {
            cpu.memory[i] = byte;
        }
        
        cpu.pc = 0;
        println!("Loaded {} bytes from {}", bytes.len(), filename);
        Ok(())
    }  
}     
