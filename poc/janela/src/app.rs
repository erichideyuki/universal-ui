//! O contrato entre a aplicação e o host. O host cria a janela (sem moldura dele), mostra os pixels que a aplicação
//! desenha e traz a entrada; a aplicação desenha tudo, moldura incluída, e diz ao host em que parte da moldura o
//! mouse está, para ele mover e redimensionar a janela do jeito nativo.
use crate::canvas::{Canvas, Font, Image, Rect};
use alloc::vec::Vec;
use crate::frame::Part;

/// O que a aplicação pede ao host.
pub trait Host {
    /// Uma fonte do host: `height` é a altura da linha da fonte, em pixels.
    fn font(&mut self, face: &str, height: i32, bold: bool) -> Font;
    /// As cores do sistema do host (COLORREF, índices COLOR_0..20), para o visual nativo.
    fn system_colors(&mut self) -> [u32; 21];
    /// Controles desenhados pelo sistema (`docs\temas.md` §6.1): o toolkit do host desenha `markup` (no Windows 11,
    /// XAML do WinUI 3) e devolve a imagem de cada parte pedida, dada pelo nome dela no markup, pelo estado visual
    /// e pela escala em milésimos (1000: o tamanho do sistema). `None` se o host não tem como.
    fn native(&mut self, _markup: &str, _parts: &[(&str, &str, u32)]) -> Option<Vec<Image>> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouse {
    Move,
    Down,
    DoubleClick,
    Up,
    /// O mouse saiu da área em que a aplicação recebe os eventos.
    Leave,
}

/// As teclas que a POC entende.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Enter,
    Escape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Command {
    #[default]
    None,
    Close,
    Minimize,
    /// Maximiza, ou restaura se já está maximizada.
    ToggleMaximize,
}

#[derive(Clone, Debug, Default)]
pub struct Reply {
    /// Algo na janela mudou e precisa ser redesenhado.
    pub repaint: bool,
    /// O que mudou, em coordenadas da janela. Vazio com `repaint` ligado: a janela inteira.
    pub areas: Vec<Rect>,
    /// Antes de redesenhar `areas`: o que a janela mostra dentro do retângulo anda tantas linhas (positivo: para
    /// baixo). É a rolagem: o host desloca o que já está desenhado e a aplicação só redesenha a faixa que apareceu.
    pub scroll: Option<(Rect, i32)>,
    pub command: Command,
}

/// O tamanho da janela e se ela está maximizada.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub w: i32,
    pub h: i32,
    pub maximized: bool,
}

pub trait App {
    fn title(&self) -> &str;
    /// Em que parte da janela o ponto está: o host arrasta pelo título e redimensiona pelas bordas.
    fn part(&mut self, win: Window, x: i32, y: i32) -> Part;
    fn mouse(&mut self, host: &mut dyn Host, win: Window, kind: Mouse, x: i32, y: i32) -> Reply;
    /// A roda do mouse girou sobre o ponto: `notches` positivo é para cima.
    fn wheel(&mut self, _win: Window, _x: i32, _y: i32, _notches: i32) -> Reply {
        Reply::default()
    }
    fn key(&mut self, _win: Window, _key: Key) -> Reply {
        Reply::default()
    }
    fn activate(&mut self, win: Window, active: bool) -> Reply;
    /// Desenha a janela no canvas, que tem o tamanho dela. A aplicação descreve sempre a janela inteira; quando só
    /// uma área está sendo repintada, o canvas descarta o resto (`Canvas::damaged`).
    fn paint(&mut self, cv: &mut Canvas, win: Window);
}
