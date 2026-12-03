//! O tema Material: os papéis de cor do Material Design 3 que a POC usa. Os valores são nossos (um esquema claro de
//! tons quentes); o que vem do Material é o modelo: cada superfície e cada texto pegam a cor de um papel, e trocar o
//! esquema troca tudo. Esquema escuro e cor dinâmica a partir do host ficam para depois.

/// COLORREF (0x00BBGGRR) a partir de 0xRRGGBB, para escrever as cores do jeito usual.
pub const fn rgb(v: u32) -> u32 {
    (v & 0xFF) << 16 | (v & 0xFF00) | (v >> 16 & 0xFF)
}

/// Mistura `b` sobre `a`: `t` de 0 (só `a`) a 255 (só `b`). É como as camadas de estado do Material (mouse em
/// cima, apertado) são feitas aqui: a cor do conteúdo misturada à do fundo.
pub fn mix(a: u32, b: u32, t: u32) -> u32 {
    let ch = |sh: u32| (((a >> sh & 0xFF) * (255 - t) + (b >> sh & 0xFF) * t) / 255) << sh;
    ch(0) | ch(8) | ch(16)
}

#[derive(Clone, Copy)]
pub struct Scheme {
    /// O fundo da janela (surface container).
    pub background: u32,
    /// Cartões e panes (surface container low).
    pub card: u32,
    /// Superfícies em destaque: a busca, as mensagens (surface bright).
    pub bright: u32,
    pub on_surface: u32,
    pub on_surface_variant: u32,
    pub outline: u32,
    pub primary: u32,
    pub on_primary: u32,
    /// O item selecionado e o indicador da navegação (secondary container).
    pub selected: u32,
    pub on_selected: u32,
    /// O botão de ação flutuante (tertiary container).
    pub fab: u32,
    pub on_fab: u32,
    /// Botões tonais.
    pub tonal: u32,
    pub on_tonal: u32,
    pub error: u32,
    pub on_error: u32,
}

impl Scheme {
    pub const fn light() -> Scheme {
        Scheme {
            background: rgb(0xECE6DB),
            card: rgb(0xF5F0E8),
            bright: rgb(0xFFFCF8),
            on_surface: rgb(0x1F1B16),
            on_surface_variant: rgb(0x6F665B),
            outline: rgb(0xD3C9BC),
            primary: rgb(0x855318),
            on_primary: rgb(0xFFFFFF),
            selected: rgb(0xFFDDB3),
            on_selected: rgb(0x2B1700),
            fab: rgb(0xD5EBC4),
            on_fab: rgb(0x12200A),
            tonal: rgb(0xF9E8DC),
            on_tonal: rgb(0x2B1700),
            error: rgb(0xB3261E),
            on_error: rgb(0xFFFFFF),
        }
    }

    /// As 21 cores do sistema equivalentes, para os controles que ainda só têm o desenho dos visuais de versão.
    pub fn system_colors(&self) -> [u32; 21] {
        let s = self;
        [
            s.outline, s.background, s.card, s.card, s.card, s.bright, s.outline, s.on_surface, s.on_surface, s.on_surface, s.outline, s.outline, s.background, s.primary, s.on_primary, s.background, s.outline, s.on_surface_variant, s.on_surface, s.on_surface_variant, s.bright,
        ]
    }
}

/// As cores dos avatares (um círculo com as iniciais: nenhuma foto entra no repositório).
pub const AVATARS: [u32; 6] = [rgb(0x5B7C99), rgb(0x8C5A3C), rgb(0x6A7F4B), rgb(0xB0704F), rgb(0x7A5C8E), rgb(0x3F7F7A)];
