use std::fs;

pub const ANCHO_PANTALLA: usize = 64;
pub const ALTO_PANTALLA: usize = 32;

//fuente de datos
const FUENTE_CHIP8: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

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
    pub rng: u32,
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
            rng: 0x12345678,
        }
    }

    pub fn pantalla(&self) -> &[u8] {
        &self.pantalla
    }

    pub fn set_tecla(&mut self, indice: usize, presionada: bool) {
        if indice < self.teclado.len() {
            self.teclado[indice] = presionada;
        }
    }

    pub fn actualizar_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }
        if self.sound_timer > 0 {
            self.sound_timer -= 1;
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
    fn ejecutar(&mut self, opcode: u16, primero: u8, x: usize, y: usize, n: u8, kk: u8, nnn: u16) {
        match (primero, opcode) {
            (_, 0x00E0) => {
                // Limpiar pantalla
                self.pantalla = [0; ANCHO_PANTALLA * ALTO_PANTALLA];
            }
            (_, 0x00EE) => {
                // Retornar de subrutina
                self.sp -= 1;
                self.pc = self.pila[self.sp as usize];
            }
            (0x0, _) => {
                // 0nnn: ignorado en intérpretes modernos de CHIP-8
            }
            (0x1, _) => {
                // Saltar a la dirección nnn
                self.pc = nnn;
            }
            (0x2, _) => {
                // Llamar a subrutina en nnn
                self.pila[self.sp as usize] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            }
            (0x3, _) => {
                // 3xkk: saltar siguiente instrucción si VX == kk
                if self.registros[x] == kk {
                    self.pc += 2;
                }
            }
            (0x4, _) => {
                if self.registros[x] != kk {
                    self.pc += 2;
                }
            }
            (0x5, _) if (opcode & 0x000F) == 0 => {
                if self.registros[x] == self.registros[y] {
                    self.pc += 2;
                }
            }
            (0x6, _) => {
                self.registros[x] = kk;
            }
            (0x7, _) => {
                // VX = VX + kk (sin acarreo)
                self.registros[x] = self.registros[x].wrapping_add(kk);
            }
            (0x8, _) => match (opcode & 0x000F) as u8 {
                0x0 => self.registros[x] = self.registros[y],
                0x1 => self.registros[x] |= self.registros[y],
                0x2 => self.registros[x] &= self.registros[y],
                0x3 => self.registros[x] ^= self.registros[y],
                0x4 => {
                    let (suma, carry) = self.registros[x].overflowing_add(self.registros[y]);
                    self.registros[x] = suma;
                    self.registros[0xF] = if carry { 1 } else { 0 };
                }
                0x5 => {
                    let (resta, borrow) = self.registros[x].overflowing_sub(self.registros[y]);
                    self.registros[x] = resta;
                    self.registros[0xF] = if !borrow { 1 } else { 0 };
                }
                0x6 => {
                    let lsb = self.registros[x] & 0x01;
                    self.registros[x] >>= 1;
                    self.registros[0xF] = lsb;
                }
                0x7 => {
                    let (resta, borrow) = self.registros[y].overflowing_sub(self.registros[x]);
                    self.registros[x] = resta;
                    self.registros[0xF] = if !borrow { 1 } else { 0 };
                }
                0xE => {
                    let msb = (self.registros[x] & 0x80) >> 7;
                    self.registros[x] <<= 1;
                    self.registros[0xF] = msb;
                }
                _ => println!("Opcode 8xy* sin implementar: {:#06X}", opcode),
            },
            (0x9, _) if (opcode & 0x000F) == 0 => {
                // 9xy0: saltar siguiente instrucción si VX != VY
                if self.registros[x] != self.registros[y] {
                    self.pc += 2;
                }
            }
            (0xA, _) => {
                // I = nnn
                self.indice = nnn;
            }
            (0xB, _) => {
                // Bnnn: PC = nnn + V0
                self.pc = nnn.wrapping_add(self.registros[0] as u16);
            }
            (0xC, _) => {
                let aleatorio = self.siguiente_aleatorio();
                self.registros[x] = aleatorio & kk;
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
            (0xE, _) if (opcode & 0x00FF) == 0x009E => {
                let tecla = (self.registros[x] & 0x0F) as usize;
                if self.teclado[tecla] {
                    self.pc += 2;
                }
            }
            (0xE, _) if (opcode & 0x00FF) == 0x00A1 => {
                let tecla = (self.registros[x] & 0x0F) as usize;
                if !self.teclado[tecla] {
                    self.pc += 2;
                }
            }
            (0xF, _) => match (opcode & 0x00FF) as u8 {
                0x0A => {
                    if let Some(tecla) = self.teclado.iter().position(|&pulsada| pulsada) {
                        self.registros[x] = tecla as u8;
                    } else {
                        self.pc -= 2;
                    }
                }
                0x07 => self.registros[x] = self.delay_timer,
                0x15 => self.delay_timer = self.registros[x],
                0x18 => self.sound_timer = self.registros[x],
                0x1E => {
                    self.indice = self.indice.wrapping_add(self.registros[x] as u16);
                }
                0x29 => {
                    let digito = (self.registros[x] & 0x0F) as u16;
                    self.indice = 0x050 + digito * 5;
                }
                0x33 => {
                    let val = self.registros[x];
                    let i = self.indice as usize;
                    self.ram[i] = val / 100;
                    self.ram[i + 1] = (val / 10) % 10;
                    self.ram[i + 2] = val % 10;
                }
                0x55 => {
                    let i = self.indice as usize;
                    for idx in 0..=x {
                        self.ram[i + idx] = self.registros[idx];
                    }
                }
                0x65 => {
                    let i = self.indice as usize;
                    for idx in 0..=x {
                        self.registros[idx] = self.ram[i + idx];
                    }
                }
                _ => println!("Opcode Fx** sin implementar: {:#06X}", opcode),
            },
            _ => {
                println!("Opcode sin implementar todavía: {:#06X}", opcode);
            }
        }
    }

    pub fn sonido_activo(&self) -> bool {
        self.sound_timer > 0
    }
    //funcion fuente de datos
    pub fn cargar_fuente(&mut self) {
        let inicio = 0x050;
        self.ram[inicio..inicio + FUENTE_CHIP8.len()].copy_from_slice(&FUENTE_CHIP8);
    }
    //carga de elementos aleatorios
    fn siguiente_aleatorio(&mut self) -> u8 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng & 0xFF) as u8
    }
}
