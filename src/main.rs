mod chip8;
use chip8::Chip8;
fn main() {
    let mut emulador = Chip8::new();
    emulador.cargar_rom("../test/IBM_logo.ch8");

    for _ in 0..20 {
        emulador.avance();
    }
    emulador.imprimir_pantalla();
}
