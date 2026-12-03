//! O runtime mínimo de signals da POC e a carga do porte de uma tela pesada. Sem `std` (só `alloc`), para o mesmo
//! código rodar no PC, no Linux i586 e num executável Win32 sem a biblioteca padrão (`win32/`).
#![no_std]
extern crate alloc;
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

// ------------------------------------------------------------------------------------------------------ runtime

pub type Id = u32;
pub const NONE: Id = u32::MAX;

pub enum Kind {
    Signal,
    /// Valor derivado: recalculado só quando lido e sujo.
    Computed(Box<dyn Fn(&mut Rt) -> i64>),
    /// Efeito: um binding da tela (escreve uma propriedade de um nó).
    Effect(Box<dyn Fn(&mut Rt)>),
}

pub struct Node {
    kind: Kind,
    value: i64,
    dirty: bool,
    queued: bool,
    /// De quem este nó depende (para desfazer as inscrições ao rodar de novo).
    sources: Vec<Id>,
    /// Quem depende deste nó.
    subs: Vec<Id>,
}

#[derive(Default)]
pub struct Rt {
    pub nodes: Vec<Node>,
    /// Quem está rodando agora (o que ele ler vira dependência).
    current: Id,
    queue: Vec<Id>,
    /// A "tela": as propriedades que os efeitos escrevem.
    pub props: Vec<i64>,
    pub effect_runs: u64,
}

impl Rt {
    pub fn new() -> Rt {
        Rt { current: NONE, ..Default::default() }
    }

    fn push(&mut self, kind: Kind, value: i64, dirty: bool) -> Id {
        self.nodes.push(Node { kind, value, dirty, queued: false, sources: Vec::new(), subs: Vec::new() });
        (self.nodes.len() - 1) as Id
    }

    pub fn signal(&mut self, value: i64) -> Id {
        self.push(Kind::Signal, value, false)
    }

    pub fn computed(&mut self, f: impl Fn(&mut Rt) -> i64 + 'static) -> Id {
        self.push(Kind::Computed(Box::new(f)), 0, true)
    }

    pub fn effect(&mut self, f: impl Fn(&mut Rt) + 'static) -> Id {
        let id = self.push(Kind::Effect(Box::new(f)), 0, true);
        self.run(id);
        id
    }

    fn track(&mut self, id: Id) {
        let cur = self.current;
        if cur != NONE && !self.nodes[cur as usize].sources.contains(&id) {
            self.nodes[cur as usize].sources.push(id);
            self.nodes[id as usize].subs.push(cur);
        }
    }

    pub fn get(&mut self, id: Id) -> i64 {
        self.track(id);
        if self.nodes[id as usize].dirty && matches!(self.nodes[id as usize].kind, Kind::Computed(_)) {
            self.run(id);
        }
        self.nodes[id as usize].value
    }

    pub fn set(&mut self, id: Id, value: i64) {
        if self.nodes[id as usize].value == value {
            return;
        }
        self.nodes[id as usize].value = value;
        self.invalidate(id);
    }

    /// Marca os dependentes como sujos; efeito sujo entra na fila, derivado sujo propaga.
    fn invalidate(&mut self, id: Id) {
        for i in 0..self.nodes[id as usize].subs.len() {
            let sub = self.nodes[id as usize].subs[i];
            let node = &mut self.nodes[sub as usize];
            if node.dirty {
                continue;
            }
            node.dirty = true;
            match node.kind {
                Kind::Effect(_) => {
                    if !node.queued {
                        node.queued = true;
                        self.queue.push(sub);
                    }
                }
                _ => self.invalidate(sub),
            }
        }
    }

    fn run(&mut self, id: Id) {
        // Desfaz as inscrições antigas: as dependências são redescobertas a cada execução.
        let sources = core::mem::take(&mut self.nodes[id as usize].sources);
        for &s in &sources {
            let subs = &mut self.nodes[s as usize].subs;
            if let Some(pos) = subs.iter().position(|&x| x == id) {
                subs.swap_remove(pos);
            }
        }
        let mut sources = sources;
        sources.clear();
        self.nodes[id as usize].sources = sources;

        let prev = core::mem::replace(&mut self.current, id);
        // A closure sai do nó enquanto roda, para poder receber o runtime inteiro.
        let kind = core::mem::replace(&mut self.nodes[id as usize].kind, Kind::Signal);
        match &kind {
            Kind::Computed(f) => {
                let v = f(self);
                self.nodes[id as usize].value = v;
            }
            Kind::Effect(f) => {
                f(self);
                self.effect_runs += 1;
            }
            Kind::Signal => {}
        }
        self.nodes[id as usize].kind = kind;
        self.nodes[id as usize].dirty = false;
        self.current = prev;
    }

    /// Roda os efeitos pendentes (uma vez por frame, no uso real).
    pub fn flush(&mut self) {
        let mut i = 0;
        while i < self.queue.len() {
            let id = self.queue[i];
            self.nodes[id as usize].queued = false;
            if self.nodes[id as usize].dirty {
                self.run(id);
            }
            i += 1;
        }
        self.queue.clear();
    }
}

// ------------------------------------------------------------------------------------------------------- carga

/// Uma tela do porte da "tela pesada" da POC web (703 componentes): 1.000 signals de estado, 300 derivados
/// (totais, filtros, textos formatados) e 2.000 bindings. Mais um signal de tema lido por 100 bindings e uma tabela
/// de 40 linhas com "selecionar tudo".
pub struct Screen {
    pub rt: Rt,
    pub state: Vec<Id>,
    pub theme: Id,
    pub select_all: Id,
}

pub fn build() -> Screen {
    let mut rt = Rt::new();
    rt.props = vec![0; 2400];
    let state: Vec<Id> = (0..1000).map(|i| rt.signal(i)).collect();
    let theme = rt.signal(0);
    let select_all = rt.signal(0);

    // 300 derivados, cada um lendo 3 signals (e 1 em cada 3 lendo outro derivado).
    let mut computed: Vec<Id> = Vec::new();
    for i in 0..300usize {
        let (a, b, c) = (state[i], state[i + 300], state[i + 600]);
        let prev = if i % 3 == 0 && i > 0 { Some(computed[i - 1]) } else { None };
        computed.push(rt.computed(move |rt| {
            let base = rt.get(a) + rt.get(b) * 2 + rt.get(c);
            base + prev.map_or(0, |p| rt.get(p))
        }));
    }
    // 1.000 bindings diretos (um signal -> uma propriedade).
    for i in 0..1000usize {
        let s = state[i];
        rt.effect(move |rt| {
            let v = rt.get(s);
            rt.props[i] = v;
        });
    }
    // 900 bindings sobre derivados (3 por derivado).
    for i in 0..900usize {
        let c = computed[i % 300];
        rt.effect(move |rt| {
            let v = rt.get(c);
            rt.props[1000 + i] = v + 1;
        });
    }
    // 100 bindings que dependem do tema.
    for i in 0..100usize {
        rt.effect(move |rt| {
            let v = rt.get(theme);
            rt.props[1900 + i] = v;
        });
    }
    // Tabela: 40 linhas, o checkbox de cada uma depende do seu signal e do "selecionar tudo".
    for i in 0..40usize {
        let row = state[900 + i];
        rt.effect(move |rt| {
            let v = rt.get(select_all) | (rt.get(row) & 1);
            rt.props[2000 + i] = v;
        });
    }
    Screen { rt, state, theme, select_all }
}
