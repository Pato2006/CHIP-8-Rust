mod chip8;
use chip8::Chip8;

fn main() {
    let mut emulador = Chip8::new();
    emulador.cargar_fuente();
    emulador.cargar_rom("../test/PONG");

    for _ in 0..500 {
        emulador.avance();
    }

    emulador.imprimir_pantalla();
}