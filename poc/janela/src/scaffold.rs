//! O scaffold: a estrutura de layout do Material Design 3. A largura disponível cai numa classe de tamanho, e a classe
//! decide onde fica a navegação (barra embaixo, rail ou rail expandido) e quantos panes o corpo mostra.
//!
//! | classe | largura | navegação | panes |
//! |---|---|---|---|
//! | compacta | menos de 600 | barra embaixo | 1 |
//! | média | 600 a 839 | rail | 1 |
//! | expandida | 840 a 1199 | rail | 2 (lista e detalhe) |
//! | grande | 1200 ou mais | rail expandido | 2 |
//!
//! A largura medida é a da nossa área, não a da tela: a mesma regra vale numa janela pequena num monitor grande.
//! As medidas (largura do rail, margens...) vêm do tema, porque o visual de um sistema operacional é mais compacto
//! que o Material.
use crate::canvas::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    Compact,
    Medium,
    Expanded,
    Large,
}

pub fn class(width: i32) -> Class {
    match width {
        ..600 => Class::Compact,
        600..840 => Class::Medium,
        840..1200 => Class::Expanded,
        _ => Class::Large,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Bottom,
    Rail,
    RailExpanded,
}

#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub rail: i32,
    pub rail_expanded: i32,
    pub bottom: i32,
    /// A margem em volta do corpo e o espaço entre os panes.
    pub pad: i32,
    pub gap: i32,
    /// A largura do pane da lista quando há dois.
    pub list: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Scaffold {
    pub class: Class,
    pub nav: Nav,
    pub nav_rect: Rect,
    /// Dois panes lado a lado; se não, só `panes[0]` vale e a aplicação escolhe o que mostrar nele.
    pub two: bool,
    pub panes: [Rect; 2],
}

pub fn layout(w: i32, h: i32, m: &Metrics) -> Scaffold {
    let class = class(w);
    let (nav, nav_rect, body) = match class {
        Class::Compact => (Nav::Bottom, [0, h - m.bottom, w, h], [m.pad, m.pad, w - m.pad, h - m.bottom]),
        Class::Large => (Nav::RailExpanded, [0, 0, m.rail_expanded, h], [m.rail_expanded, m.pad, w - m.pad, h - m.pad]),
        _ => (Nav::Rail, [0, 0, m.rail, h], [m.rail, m.pad, w - m.pad, h - m.pad]),
    };
    let two = class >= Class::Expanded;
    let panes = if two {
        let list = m.list.min((body[2] - body[0] - m.gap) / 2);
        [[body[0], body[1], body[0] + list, body[3]], [body[0] + list + m.gap, body[1], body[2], body[3]]]
    } else {
        [body, [0; 4]]
    };
    Scaffold { class, nav, nav_rect, two, panes }
}
