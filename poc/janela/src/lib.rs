//! POC: uma janela nossa no desktop, desenhada inteira por nós (moldura e controles), a partir do que o UniversalBox
//! já tinha: os visuais dos controles (`personality/win16/src/user/visual.rs`), a moldura do 3.11 (`frame.rs`) e, do
//! cliente do Windows, o teste de onde o mouse está na moldura e a técnica de pegar os glifos das fontes do host.
//!
//! Lá esse código vive preso à sessão do box (o GDI do convidado, o pipe, a memória compartilhada). Aqui ele é um
//! crate à parte, sem `std`: o desenho vai para um `Canvas` em memória e o host só mostra os pixels e traz a entrada.
#![no_std]
extern crate alloc;

pub mod app;
pub mod canvas;
pub mod components;
pub mod configurator;
pub mod demo;
pub mod frame;
pub mod icons;
pub mod kit;
pub mod layout;
pub mod lite;
pub mod lite_colors;
pub mod lite_icons;
pub mod m3;
pub mod mail;
pub mod os_icon;
pub mod paint;
pub mod scaffold;
pub mod theme;
pub mod theme_choice;
pub mod theme_classic;
pub mod theme_host;
pub mod theme_material;
pub mod tokens;
pub mod vector;
pub mod visual;
#[cfg(windows)]
pub mod rt;
#[cfg(windows)]
pub mod win32;
#[cfg(windows)]
pub mod winui;
