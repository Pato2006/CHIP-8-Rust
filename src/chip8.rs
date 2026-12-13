pub const ANCHO_PANTALLA: usize = 64;
pub const ALTO_PANTALLA: usize = 32;

pub struct Chip8 {
    pub ram: [u8; 4096],
    pub registros: [u8; 16], 
    pub indice: u16,         
    pub pc: u16,             // contador (inicia en 0x200)
    pub pila: [u16; 16],
    pub sp: u8,              // puntero de pila
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub pantalla: [u8; ANCHO_PANTALLA * ALTO_PANTALLA],
    pub teclado: [bool; 16],
}

impl Chip8 {   //constructor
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
}