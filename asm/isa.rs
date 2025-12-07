// This is the old ISA
// #[path = "../cpu.rs"]
// mod cpu;
// use cpu::KoshkaCPU;
// 
// pub enum Instruction {
//     Nop, // 0
//     Mov(u8, u8), // 1
//     Add(u8, u8), // 2
//     Sub(u8, u8), // 3
//     Mul(u8, u8), // 4
//     Div(u8, u8), // 5
//     Hlt, // 6
//     Regr, // 7
// }
// 
// impl Instruction {
//     pub fn new(opcode: u8) -> Self {
//         match opcode {
//             0 => Instruction::Nop,
//             1 => Instruction::Mov(0, 0),  
//             2 => Instruction::Add(0, 0),
//             3 => Instruction::Sub(0, 0),
//             4 => Instruction::Mul(0, 0),
//             5 => Instruction::Div(0, 0),
//             6 => Instruction::Hlt,
//             7 => Instruction::Regr,
//             _ => panic!("invalid_opcode"),
//         }
//     }
//     
//     fn common(&self, cpu: &mut crate::KoshkaCPU, pc_increment: u8) {
//         cpu.pc = cpu.pc.wrapping_add(pc_increment as u16);
//     }
// 
//     pub fn execute(&self, cpu: &mut crate::cpu::KoshkaCPU) {
//         match self {
//             Instruction::Nop => {
//                 ()
//             },
//             Instruction::Mov(arg1, arg2) => {
//                 cpu.k[*arg1 as usize] = *arg2;
//                 self.common(cpu, 3);
//             },
//             Instruction::Add(arg1, arg2) => {
//                 cpu.kadd(*arg1, *arg2);
//                 self.common(cpu, 3);                   
//             },
//             Instruction::Sub(arg1, arg2) => {
//                 cpu.ksub(*arg1, *arg2);
//                 self.common(cpu, 3);
//             },
//             Instruction::Mul(arg1, arg2) => {
//                 cpu.kmul(*arg1, *arg2);
//                 self.common(cpu, 3);
//             },
//             Instruction::Div(arg1, arg2) => {
//                 cpu.kdiv(*arg1, *arg2);
//                 self.common(cpu, 3);
//             },
//             Instruction::Hlt => {
//                 loop {}  
//             },
//             Instruction::Regr => {
//                 for i in 0..5 {
//                     cpu.k[i] = 0;
//                 }
//             },
//             _ => {
//                 KoshkaCPU::panic_cpu("unknown_inst");
//                 self.common(cpu, 1);
//             }
//         }
//     }
// }
use crate::cpu::KoshkaCPU;
use crate::ia::ia::InvokeAction;

use crate::video::VideoController;

pub struct Instruction;

impl Instruction {
    pub fn Nop(cpu: &mut crate::cpu::KoshkaCPU) {
        ();
    }

    pub fn Mov(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.k[arg1 as usize] = arg2;
    }

    pub fn MovRR(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.k[arg1 as usize] = cpu.k[arg2 as usize];
    }
    
    pub fn Add(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kadd(arg1, arg2);
    }

    pub fn AddRI(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kadd(cpu.k[arg1 as usize], arg2);
    }

    pub fn AddRR(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kadd(cpu.k[arg1 as usize], cpu.k[arg2 as usize]);
    }

    pub fn Sub(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.ksub(arg1, arg2);
    }

    pub fn SubRI(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.ksub(cpu.k[arg1 as usize], arg2);
    }

    pub fn SubRR(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.ksub(cpu.k[arg1 as usize], cpu.k[arg2 as usize]);
    }

    pub fn Mul(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kmul(arg1, arg2);
    }
    
    pub fn MulRI(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kmul(cpu.k[arg1 as usize], arg2);
    }

    pub fn MulRR(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kmul(cpu.k[arg1 as usize], cpu.k[arg2 as usize]);
    }

    pub fn Div(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kdiv(arg1, arg2);
    }

    pub fn DivRI(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kdiv(cpu.k[arg1 as usize], arg2);
    }

    pub fn DivRR(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kdiv(cpu.k[arg1 as usize], cpu.k[arg2 as usize]);
    }

    pub fn Inc(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8) {
        cpu.k[arg1 as usize] = cpu.k[arg1 as usize].wrapping_add(1);
    }


    pub fn Dec(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8) {
        cpu.k[arg1 as usize] = cpu.k[arg1 as usize].wrapping_sub(1);
    }

    pub fn And(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.k[arg1 as usize] = cpu.k[arg1 as usize] & arg2;
    }

    pub fn AndRR(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.k[arg1 as usize] = cpu.k[arg1 as usize] & cpu.k[arg2 as usize];
    }

    pub fn Or(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.k[arg1 as usize] = cpu.k[arg1 as usize] | arg2;
    }

    pub fn OrRR(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.k[arg1 as usize] = cpu.k[arg1 as usize] | cpu.k[arg2 as usize];
    }

    pub fn Regr(cpu: &mut crate::cpu::KoshkaCPU) {
        for i in 0..5 {
            cpu.k[i] = 0;
        }
    }

    pub fn Cmp(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kcmp(arg1, arg2); 
    }

    pub fn CmpRR(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kcmp(cpu.k[arg1 as usize], cpu.k[arg2 as usize]);
    }

    pub fn CmpRI(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.kcmp(cpu.k[arg1 as usize], arg2);
    }

    pub fn Goto(cpu: &mut crate::cpu::KoshkaCPU, arg: u16) {
        cpu.pc = arg;
    }

    pub fn Gnz(cpu: &mut crate::cpu::KoshkaCPU, arg: u16) {
        if KoshkaCPU::ZF(cpu) != 0 {
            Self::Goto(cpu, arg);
        } else {
            cpu.pc = cpu.pc.wrapping_add(3);
        }
    }

    pub fn Gz(cpu: &mut crate::cpu::KoshkaCPU, arg: u16) {
        if KoshkaCPU::ZF(cpu) == 0 {
            Self::Goto(cpu, arg);
        } else {
            cpu.pc = cpu.pc.wrapping_add(3);
        }
    }

    pub fn Hb(cpu: &mut crate::cpu::KoshkaCPU, arg: u8) {
        let hibyte = arg >> 4;  
        if cpu.verbose { VideoController::dispd(&format!("hb({:02X}) = {:X}", arg, hibyte)); }
    }   

    pub fn HbR(cpu: &mut crate::cpu::KoshkaCPU, arg: u8) {
        cpu.k[arg as usize] = cpu.k[arg as usize] & 0x0F;
        if cpu.verbose { VideoController::dispd(&format!("hb({:02X}) = {:X}", arg, cpu.k[arg as usize] & 0x0F)); }
    }

    pub fn Lb(cpu: &mut crate::cpu::KoshkaCPU, arg: u8) {
        let lowbyte = arg & 0x0F; 
        if cpu.verbose { VideoController::dispd(&format!("lb({:02X}) = {:X}", arg, lowbyte)); }
    }
    
    pub fn LbR(cpu: &mut crate::cpu::KoshkaCPU, arg: u8) {
        cpu.k[arg as usize] = cpu.k[arg as usize] & 0xF0;
        if cpu.verbose { VideoController::dispd(&format!("lb({:02X}) = {:X}", arg, cpu.k[arg as usize] & 0xF0)); }
    }

    pub fn Push(cpu: &mut crate::cpu::KoshkaCPU, arg: u16) {
        cpu.push(arg);
    }

    pub fn Pop(cpu: &mut crate::cpu::KoshkaCPU, arg: u8) {
        cpu.k[arg as usize] = cpu.pop().unwrap_or(0) as u8;
    }

    pub fn Load(cpu: &mut crate::cpu::KoshkaCPU, arg1: u8, arg2: u8) {
        cpu.memory[arg2 as usize] = cpu.k[arg1 as usize];
    }

    pub fn Hlt(cpu: &mut crate::cpu::KoshkaCPU) -> ! {
        loop {}
    }

}
