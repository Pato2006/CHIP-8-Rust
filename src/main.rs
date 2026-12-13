mod chip8;
use chip8::Chip8;
fn main() {
    let mut emulador = Chip8::new();
    println!("pc: {:#X}", emulador.pc);
}
