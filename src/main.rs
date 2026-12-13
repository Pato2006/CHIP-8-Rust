use std::time::{Duration, Instant};

use minifb::{Key, Window, WindowOptions};

use rodio::source::{SineWave, Source};
use rodio::{OutputStreamBuilder, Sink};

mod chip8;
use chip8::Chip8;

const ANCHO: usize = 64;
const ALTO: usize = 32;
const CICLOS_POR_FRAME: usize = 10;
const INTERVALO_60HZ: Duration = Duration::from_nanos(16_666_667);

fn actualizar_teclado(window: &Window, emu: &mut Chip8) {
    let mapa: [(Key, usize); 16] = [
        (Key::Key1, 0x1),
        (Key::Key2, 0x2),
        (Key::Key3, 0x3),
        (Key::Key4, 0xC),
        (Key::Q, 0x4),
        (Key::W, 0x5),
        (Key::E, 0x6),
        (Key::R, 0xD),
        (Key::A, 0x7),
        (Key::S, 0x8),
        (Key::D, 0x9),
        (Key::F, 0xE),
        (Key::Z, 0xA),
        (Key::X, 0x0),
        (Key::C, 0xB),
        (Key::V, 0xF),
    ];

    for (tecla_os, indice_chip8) in mapa {
        emu.set_tecla(indice_chip8, window.is_key_down(tecla_os));
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut emu = Chip8::new();
    emu.cargar_fuente();
    emu.cargar_rom("test/glitchGhost.ch8");

    let mut options = WindowOptions::default();
    options.scale = minifb::Scale::X16;

    let mut window = Window::new("CHIP-8 ", ANCHO, ALTO, options)?;
    window.set_target_fps(60);

    let mut buffer = vec![0u32; ANCHO * ALTO];
    let mut ultimo_tick = Instant::now();
    //sonido
    let mut stream = OutputStreamBuilder::open_default_stream()?;
    stream.log_on_drop(false);
    let sink = Sink::connect_new(stream.mixer());

    let onda_cuadrada = SineWave::new(440.0)
        .amplify(0.10)
        .take_duration(Duration::from_secs(3600))
        .repeat_infinite();

    sink.append(onda_cuadrada);
    sink.pause();
    // configuracion de frecuencia y volumen
    let onda_cuadrada = SineWave::new(440.0)
        .amplify(0.10)
        .take_duration(Duration::from_secs(3600))
        .repeat_infinite();

    sink.append(onda_cuadrada);
    sink.pause();
    while window.is_open() && !window.is_key_down(Key::Escape) {
        actualizar_teclado(&window, &mut emu);

        let ahora = Instant::now();
        if ahora.duration_since(ultimo_tick) >= INTERVALO_60HZ {
            ultimo_tick = ahora;

            for _ in 0..CICLOS_POR_FRAME {
                emu.avance();
            }
            //carga del sonido
            if emu.sonido_activo() {
                sink.play();
            } else {
                sink.pause();
            }
            emu.actualizar_timers();
        }

        let pantalla = emu.pantalla();
        for (i, pixel) in pantalla.iter().enumerate() {
            buffer[i] = if *pixel == 1 { 0x00FFFFFF } else { 0x00000000 };
        }

        window.update_with_buffer(&buffer, ANCHO, ALTO)?;
    }

    Ok(())
}
