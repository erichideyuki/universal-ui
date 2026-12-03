//! Gerado por poc/material-desktop/gerar-cores.mjs a partir do cálculo de cor do mockup: não edite à mão.
//! Os esquemas de cor das cores de teste, em COLORREF (0x00BBGGRR): `SCHEMES[cor][cálculo do Material][escuro]`.

#[derive(Clone, Copy, Debug)]
pub struct Scheme {
    pub primary: u32,
    pub on_primary: u32,
    pub primary_container: u32,
    pub on_primary_container: u32,
    pub secondary_container: u32,
    pub on_secondary_container: u32,
    pub surface: u32,
    pub surface_low: u32,
    pub surface_container: u32,
    pub surface_high: u32,
    pub surface_highest: u32,
    pub on_surface: u32,
    pub on_surface_variant: u32,
    pub outline: u32,
    pub outline_variant: u32,
    pub error: u32,
    pub on_error: u32,
}

/// As cores de teste: nome e a cor escolhida.
pub const SEEDS: [(&str, u32); 6] = [("Azul", 0x915F41), ("Verde", 0x327D2E), ("Vermelho", 0x1E26B3), ("Roxo", 0xA45067), ("Laranja", 0x125BC7), ("Petróleo", 0x6D6900)];

pub static SCHEMES: [[[Scheme; 2]; 2]; 6] = [
    // Azul
    [
        [
            Scheme { primary: 0x915F41, on_primary: 0xFFFFFF, primary_container: 0xDECFC6, on_primary_container: 0x332117, secondary_container: 0xE9DFD9, on_secondary_container: 0x2C1D14, surface: 0xFEFDFD, surface_low: 0xF2F0EF, surface_container: 0xE9E7E5, surface_high: 0xE3E0DE, surface_highest: 0xD9D5D3, on_surface: 0x1F1B1B, on_surface_variant: 0x4E4747, outline: 0x7E7777, outline_variant: 0xCCC6C6, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0xC3A797, on_primary: 0x332117, primary_container: 0x5E3E2A, on_primary_container: 0xE9DFD9, secondary_container: 0x4C3A31, on_secondary_container: 0xEFE7E3, surface: 0x25211F, surface_low: 0x221D1C, surface_container: 0x181413, surface_high: 0x322C2A, surface_highest: 0x3D3735, on_surface: 0xE8E4E4, on_surface_variant: 0xCCC6C6, outline: 0x979090, outline_variant: 0x4C4646, error: 0xABB4FF, on_error: 0x050069 },
        ],
        [
            Scheme { primary: 0x915F41, on_primary: 0xFFFFFF, primary_container: 0xFFE3D6, on_primary_container: 0x461A00, secondary_container: 0xF9E2DA, on_secondary_container: 0x2B1C13, surface: 0xFFFBFD, surface_low: 0xFAF3F3, surface_container: 0xF4EDED, surface_high: 0xEEE8E7, surface_highest: 0xE9E2E2, on_surface: 0x201C19, on_surface_variant: 0x4E4744, outline: 0x7F7774, outline_variant: 0xD0C6C4, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0xFFC7AA, on_primary: 0x5F300A, primary_container: 0x774727, on_primary_container: 0xFFE3D6, secondary_container: 0x59473E, on_secondary_container: 0xF9E2DA, surface: 0x24201D, surface_low: 0x201C19, surface_container: 0x181311, surface_high: 0x2F2A28, surface_highest: 0x3A3533, on_surface: 0xE9E2E2, on_surface_variant: 0xD0C6C4, outline: 0x99908E, outline_variant: 0x4E4744, error: 0xAAB3FF, on_error: 0x01006C },
        ],
    ],
    // Verde
    [
        [
            Scheme { primary: 0x327D2E, on_primary: 0xFFFFFF, primary_container: 0xC2D8C0, on_primary_container: 0x122C10, secondary_container: 0xD6E5D5, on_secondary_container: 0x0F260E, surface: 0xFDFEFD, surface_low: 0xEEF1EE, surface_container: 0xE5E8E4, surface_high: 0xDDE2DD, surface_highest: 0xD2D7D2, on_surface: 0x1F1B1B, on_surface_variant: 0x4E4747, outline: 0x7E7777, outline_variant: 0xCCC6C6, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0x8EB88C, on_primary: 0x122C10, primary_container: 0x21511E, on_primary_container: 0xD6E5D5, secondary_container: 0x2F432B, on_secondary_container: 0xE0ECE0, surface: 0x22221F, surface_low: 0x1E1E1B, surface_container: 0x151513, surface_high: 0x2D2D29, surface_highest: 0x383834, on_surface: 0xE8E4E4, on_surface_variant: 0xCCC6C6, outline: 0x979090, outline_variant: 0x4C4646, error: 0xABB4FF, on_error: 0x050069 },
        ],
        [
            Scheme { primary: 0x39693C, on_primary: 0xFFFFFF, primary_container: 0xB4F0BC, on_primary_container: 0x002200, secondary_container: 0xCEE8D6, on_secondary_container: 0x0F1F11, surface: 0xF4FDFA, surface_low: 0xEBF5F1, surface_container: 0xE6EFEC, surface_high: 0xE0E9E6, surface_highest: 0xDBE4E0, on_surface: 0x171D19, on_surface_variant: 0x404942, outline: 0x6F7972, outline_variant: 0xBDC9C2, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0x9AD3A1, on_primary: 0x0F390A, primary_container: 0x245024, on_primary_container: 0xB4F0BC, secondary_container: 0x384B3B, on_secondary_container: 0xCEE8D6, surface: 0x1B211D, surface_low: 0x171D19, surface_container: 0x0F1410, surface_high: 0x252B27, surface_highest: 0x303632, on_surface: 0xDBE4E0, on_surface_variant: 0xBDC9C2, outline: 0x88938C, outline_variant: 0x404942, error: 0xAAB3FF, on_error: 0x01006C },
        ],
    ],
    // Vermelho
    [
        [
            Scheme { primary: 0x1E26B3, on_primary: 0xFFFFFF, primary_container: 0xBCBEE8, on_primary_container: 0x0B0D3F, secondary_container: 0xD2D4F0, on_secondary_container: 0x090B36, surface: 0xFDFDFE, surface_low: 0xEDEEF3, surface_container: 0xE4E4EB, surface_high: 0xDCDCE5, surface_highest: 0xD1D1DB, on_surface: 0x1F1B1B, on_surface_variant: 0x4E4747, outline: 0x7E7777, outline_variant: 0xCCC6C6, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0x8388D5, on_primary: 0x0B0D3F, primary_container: 0x141974, on_primary_container: 0xD2D4F0, secondary_container: 0x292953, on_secondary_container: 0xDDDEF4, surface: 0x211E24, surface_low: 0x1D1A20, surface_container: 0x141317, surface_high: 0x2C2930, surface_highest: 0x36333C, on_surface: 0xE8E4E4, on_surface_variant: 0xCCC6C6, outline: 0x979090, outline_variant: 0x4C4646, error: 0xABB4FF, on_error: 0x050069 },
        ],
        [
            Scheme { primary: 0x424A90, on_primary: 0xFFFFFF, primary_container: 0xD5DAFF, on_primary_container: 0x06093B, secondary_container: 0xD5DAFF, on_secondary_container: 0x12152C, surface: 0xFCFCFC, surface_low: 0xEEF0FF, surface_container: 0xE7EAFC, surface_high: 0xE1E4F7, surface_highest: 0xDCDEF1, on_surface: 0x181923, on_surface_variant: 0x414353, outline: 0x707385, outline_variant: 0xBEC2D8, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0xA9B4FF, on_primary: 0x181E56, primary_container: 0x2C3473, on_primary_container: 0xD5DAFF, secondary_container: 0x3B3F5D, on_secondary_container: 0xD5DAFF, surface: 0x1C1D27, surface_low: 0x181923, surface_container: 0x10111A, surface_high: 0x262832, surface_highest: 0x31323D, on_surface: 0xDCDEF1, on_surface_variant: 0xBEC2D8, outline: 0x898CA0, outline_variant: 0x414353, error: 0xAAB3FF, on_error: 0x01006C },
        ],
    ],
    // Roxo
    [
        [
            Scheme { primary: 0xA45067, on_primary: 0xFFFFFF, primary_container: 0xE4CBD1, on_primary_container: 0x391C24, secondary_container: 0xEDDCE1, on_secondary_container: 0x31181F, surface: 0xFEFDFD, surface_low: 0xF3EFF0, surface_container: 0xEAE6E7, surface_high: 0xE4DFE0, surface_highest: 0xDAD4D6, on_surface: 0x1F1B1B, on_surface_variant: 0x4E4747, outline: 0x7E7777, outline_variant: 0xCCC6C6, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0xCD9FAB, on_primary: 0x391C24, primary_container: 0x6B3443, on_primary_container: 0xEDDCE1, secondary_container: 0x51353C, on_secondary_container: 0xF1E5E8, surface: 0x262021, surface_low: 0x221C1D, surface_container: 0x181415, surface_high: 0x332B2C, surface_highest: 0x3E3637, on_surface: 0xE8E4E4, on_surface_variant: 0xCCC6C6, outline: 0x979090, outline_variant: 0x4C4646, error: 0xABB4FF, on_error: 0x050069 },
        ],
        [
            Scheme { primary: 0x8F5565, on_primary: 0xFFFFFF, primary_container: 0xFFDDE9, on_primary_container: 0x471020, secondary_container: 0xF8DEE8, on_secondary_container: 0x2B191E, surface: 0xFCFCFC, surface_low: 0xFAF2F8, surface_container: 0xF4ECF2, surface_high: 0xEEE6EC, surface_highest: 0xE9E0E6, on_surface: 0x201B1D, on_surface_variant: 0x4E4549, outline: 0x7F757A, outline_variant: 0xCFC4CA, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0xFEBDCF, on_primary: 0x5D2736, primary_container: 0x753D4D, on_primary_container: 0xFFDDE9, secondary_container: 0x58444A, on_secondary_container: 0xF8DEE8, surface: 0x241F21, surface_low: 0x201B1D, surface_container: 0x181214, surface_high: 0x2F292B, surface_highest: 0x3A3436, on_surface: 0xE9E0E6, on_surface_variant: 0xCFC4CA, outline: 0x998F94, outline_variant: 0x4E4549, error: 0xAAB3FF, on_error: 0x01006C },
        ],
    ],
    // Laranja
    [
        [
            Scheme { primary: 0x125BC7, on_primary: 0xFFFFFF, primary_container: 0xB8CEEE, on_primary_container: 0x062046, secondary_container: 0xD0DEF4, on_secondary_container: 0x051B3C, surface: 0xFDFDFE, surface_low: 0xEDF0F4, surface_container: 0xE3E7EC, surface_high: 0xDBE0E6, surface_highest: 0xD0D5DC, on_surface: 0x1F1B1B, on_surface_variant: 0x4E4747, outline: 0x7E7777, outline_variant: 0xCCC6C6, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0x7DA5E0, on_primary: 0x062046, primary_container: 0x0C3B81, on_primary_container: 0xD0DEF4, secondary_container: 0x263959, on_secondary_container: 0xDBE6F7, surface: 0x202025, surface_low: 0x1D1D21, surface_container: 0x141417, surface_high: 0x2C2C31, surface_highest: 0x36363D, on_surface: 0xE8E4E4, on_surface_variant: 0xCCC6C6, outline: 0x979090, outline_variant: 0x4C4646, error: 0xABB4FF, on_error: 0x050069 },
        ],
        [
            Scheme { primary: 0x2A4E8D, on_primary: 0xFFFFFF, primary_container: 0xCADBFF, on_primary_container: 0x000D38, secondary_container: 0xCADBFF, on_secondary_container: 0x0B162B, surface: 0xFCFCFC, surface_low: 0xEBF1FF, surface_container: 0xE3EAFC, surface_high: 0xDDE5F6, surface_highest: 0xD8DFF0, on_surface: 0x151A22, on_surface_variant: 0x3D4452, outline: 0x6C7385, outline_variant: 0xB9C2D7, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0x90B6FF, on_primary: 0x022254, primary_container: 0x153770, on_primary_container: 0xCADBFF, secondary_container: 0x32405C, on_secondary_container: 0xCADBFF, surface: 0x191E27, surface_low: 0x151A22, surface_container: 0x0E121A, surface_high: 0x232832, surface_highest: 0x2E333D, on_surface: 0xD8DFF0, on_surface_variant: 0xB9C2D7, outline: 0x848DA0, outline_variant: 0x3D4452, error: 0xAAB3FF, on_error: 0x01006C },
        ],
    ],
    // Petróleo
    [
        [
            Scheme { primary: 0x6D6900, on_primary: 0xFFFFFF, primary_container: 0xD3D2B3, on_primary_container: 0x262500, secondary_container: 0xE2E1CC, on_secondary_container: 0x212000, surface: 0xFEFEFC, surface_low: 0xF1F0EC, surface_container: 0xE8E7E2, surface_high: 0xE1E0DA, surface_highest: 0xD6D6CE, on_surface: 0x1F1B1B, on_surface_variant: 0x4E4747, outline: 0x7E7777, outline_variant: 0xCCC6C6, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0xAFAD73, on_primary: 0x262500, primary_container: 0x474400, on_primary_container: 0xE2E1CC, secondary_container: 0x413D1D, on_secondary_container: 0xE9E9D9, surface: 0x24211D, surface_low: 0x201D19, surface_container: 0x171511, surface_high: 0x302C27, surface_highest: 0x3B3731, on_surface: 0xE8E4E4, on_surface_variant: 0xCCC6C6, outline: 0x979090, outline_variant: 0x4C4646, error: 0xABB4FF, on_error: 0x050069 },
        ],
        [
            Scheme { primary: 0x6E6900, on_primary: 0xFFFFFF, primary_container: 0xF5F19C, on_primary_container: 0x232100, secondary_container: 0xE9E8CC, on_secondary_container: 0x201F04, surface: 0xFDFDF7, surface_low: 0xF5F5EF, surface_container: 0xEFEFE9, surface_high: 0xE9E9E3, surface_highest: 0xE3E4DD, on_surface: 0x1D1D16, on_surface_variant: 0x49493F, outline: 0x79796F, outline_variant: 0xC9C8BE, error: 0x1A1ABA, on_error: 0xFFFFFF },
            Scheme { primary: 0xD8D480, on_primary: 0x3A3700, primary_container: 0x535000, on_primary_container: 0xF5F19C, secondary_container: 0x4C4B32, on_secondary_container: 0xE9E8CC, surface: 0x21211A, surface_low: 0x1D1D16, surface_container: 0x15140E, surface_high: 0x2B2B25, surface_highest: 0x363630, on_surface: 0xE3E4DD, on_surface_variant: 0xC9C8BE, outline: 0x939389, outline_variant: 0x49493F, error: 0xAAB3FF, on_error: 0x01006C },
        ],
    ],
];
