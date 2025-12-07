use crate::cpu::{self, KoshkaCPU};

#[derive(Debug)]
pub struct KEpoch { 
    pub d: u8,
    pub m: u8,
    pub y: u16,  
}

impl KEpoch {
    pub fn new(d: u8, m: u8, y: u16, cpu: &mut crate::cpu::KoshkaCPU) -> Result<Self, &'static str> {
        if y < 2000 {
            KoshkaCPU::panic_cpu(cpu, "invalid_k_epoch");
        }
        let y_formatted = y - 2000;
        
        Ok(Self {
            d,
            m, 
            y: y_formatted
        })
    }

    pub fn format(&self) -> String {
        format!("{:02};{:02};{:02}", self.d, self.m, self.y)
    }
    
}

