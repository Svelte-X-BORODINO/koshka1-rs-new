pub struct VideoController {
        vram: [u8; 80 * 25 * 2],
        buf: [u8; 2000],
}


impl VideoController {
        pub fn new() -> Self { 
            Self { 
                vram: [0; 80 * 25 * 2], buf: [0; 2000]  
            }
        }
    
        pub fn disp(txt: &str) {
            println!("{}", txt.to_string());
        }
    
        pub fn dispd(msg: &str) {
            println!("[*] {}", msg);
        }
}

