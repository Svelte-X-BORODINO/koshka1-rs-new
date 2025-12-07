#[path = "./video.rs"]
mod video;
mod flags;

use video::VideoController;

#[path = "./cpu.rs"]
mod cpu;
use cpu::KoshkaCPU;

mod progs;
use progs::bios::KoshkaBIOS;

mod asm;
use asm::isa::Instruction;
use asm::asm::KRSAssembler;

mod k_epoch;
use k_epoch::k_epoch::KEpoch;

mod ia;
use ia::ia::InvokeAction;
use std::env::args;
fn main() { 
    let args: Vec<String> = args().collect();
    let verbose = args.contains(&"-verbose".to_string());
    let mut cpu: KoshkaCPU = KoshkaCPU::new(verbose);
    VideoController::dispd("CPU Initialized");
    let mut video: VideoController = VideoController::new();
    VideoController::dispd("Video Initialized");
    let ia_table = InvokeAction::init(); // fuckin shit(я фан xi816(говнокор имба))
    let epoch = KEpoch::new(0, 0, 2000, &mut cpu).unwrap();
    if verbose {
        VideoController::dispd("WARNING: Verbose mode enabled");
    }
    cpu.kadv = "koshka v turne";
    KoshkaBIOS::shell(&mut cpu, &ia_table, &epoch);
}

