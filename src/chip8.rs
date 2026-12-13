use std::fs;

pub const ANCHO_PANTALLA: usize = 64;
pub const ALTO_PANTALLA: usize = 32;

pub struct Chip8 {
    pub ram: [u8; 4096],
    pub registros: [u8; 16],
    pub indice: u16,
    pub pc: u16, // contador (inicia en 0x200)
    pub pila: [u16; 16],
    pub sp: u8, // puntero de pila
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub pantalla: [u8; ANCHO_PANTALLA * ALTO_PANTALLA],
    pub teclado: [bool; 16],
}

impl Chip8 {
    //constructor
    pub fn new() -> Self {
        Self {
            ram: [0; 4096],
            registros: [0; 16],
            indice: 0,
            pc: 0x200,
            pila: [0; 16],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            pantalla: [0; ANCHO_PANTALLA * ALTO_PANTALLA],
            teclado: [false; 16],
        }
    }
    pub fn cargar_rom(&mut self, ruta: &str) {
        let bytes = fs::read(ruta).expect("No se pudo leer la ROM");
        let inicio = 0x200;

        assert!(
            bytes.len() <= self.ram.len() - inicio,
            "La ROM es demasiado grande para la memoria del CHIP-8"
        );

        self.ram[inicio..inicio + bytes.len()].copy_from_slice(&bytes);
        self.pc = 0x200;
    }
    fn ejecutar(&mut self, opcode: u16, primero: u8, x: usize, y: usize, n: u8, kk: u8, nnn: u16) {
        match (primero, opcode) {
            (_, 0x00E0) => {
                // Limpiar pantalla
                self.pantalla = [0; ANCHO_PANTALLA * ALTO_PANTALLA];
            }
            (0x1, _) => {
                // Saltar a la dirección nnn
                self.pc = nnn;
            }
            (0x6, _) => {
                // VX = kk
                self.registros[x] = kk;
            }
            (0x7, _) => {
                // VX = VX + kk (sin acarreo)
                self.registros[x] = self.registros[x].wrapping_add(kk);
            }
            (0xA, _) => {
                // I = nnn
                self.indice = nnn;
            }
            (0xD, _) => {
                let x_base = (self.registros[x] as usize) % ANCHO_PANTALLA;
                let y_base = (self.registros[y] as usize) % ALTO_PANTALLA;
                let alto = n as usize;

                self.registros[0xF] = 0;

                for fila in 0..alto {
                    let py = y_base + fila;
                    if py >= ALTO_PANTALLA {
                        break;
                    }

                    let dir_sprite = (self.indice as usize) + fila;
                    let byte_sprite = self.ram[dir_sprite];

                    for bit in 0..8 {
                        let px = x_base + bit;
                        if px >= ANCHO_PANTALLA {
                            break;
                        }

                        let pixel_sprite = if (byte_sprite & (0x80 >> bit)) != 0 {
                            1
                        } else {
                            0
                        };
                        if pixel_sprite == 1 {
                            let idx = py * ANCHO_PANTALLA + px;
                            if self.pantalla[idx] == 1 {
                                self.registros[0xF] = 1;
                            }
                            self.pantalla[idx] ^= 1;
                        }
                    }
                }
            }
            _ => {
                println!("Opcode sin implementar todavía: {:#06X}", opcode);
            }
        }
    }

    pub fn avance(&mut self) {
        let i = self.pc as usize;
        let opcode = ((self.ram[i] as u16) << 8) | (self.ram[i + 1] as u16);
        self.pc += 2;

        let primero = ((opcode & 0xF000) >> 12) as u8;
        let x = ((opcode & 0x0F00) >> 8) as usize;
        let y = ((opcode & 0x00F0) >> 4) as usize;
        let n = (opcode & 0x000F) as u8;
        let kk = (opcode & 0x00FF) as u8;
        let nnn = opcode & 0x0FFF;

        self.ejecutar(opcode, primero, x, y, n, kk, nnn);
    }
    
    pub fn imprimir_pantalla(&self) {
        for y in 0..ALTO_PANTALLA {
            for x in 0..ANCHO_PANTALLA {
                let p = self.pantalla[y * ANCHO_PANTALLA + x];
                print!("{}", if p == 1 { "#" } else { "." });
            }
            println!();
        }
    }
}
