// SPDX-License-Identifier: MPL-2.0

//! A place where the app draws.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use uui_core::shape::intersect;
use uui_core::{Access, Env, Extent, Measure, Paint, Rect, Role, Widget, upright};
use uui_paint::{Cache, Matrix, Painter, RectF};

/// What a [`Canvas`] shows. A closure is one.
pub trait Draw: 'static {
    /// Draws all of it, over what is behind, in logical pixels from its top left corner; `size` is how large it came out.
    /// Only a part may be seen ([`Painter::view`]): the rest is cut, and need not be drawn.
    ///
    /// The same drawing has to come out until the app tells that it changed, for it is asked again for any part, at any time.
    fn draw(&self, p: &mut Painter<'_>, size: (f64, f64));
}

impl<F: Fn(&mut Painter<'_>, (f64, f64)) + 'static> Draw for F {
    fn draw(&self, p: &mut Painter<'_>, size: (f64, f64)) {
        self(p, size);
    }
}

/// A drawing of the app in the tree (`docs/drawing.md`).
///
/// ```
/// use uui_paint::{Brush, Color, FillRule, Painter, Path};
/// use uui_surfaces::Canvas;
///
/// let bar = Canvas::new((100, 20), |p: &mut Painter<'_>, (w, h): (f64, f64)| {
///     let mut path = Path::new();
///     path.round_rect([0.0, 0.0, w, h], h / 2.0);
///     p.fill(&path, &Brush::Solid(Color::rgb(0x3060C0)), FillRule::NonZero);
/// });
/// ```
///
/// It is told to screen readers as an image, by the name it has. In a window from right to left the drawing is not turned over.
pub struct Canvas<D: Draw> {
    drawing: D,
    size: (i32, i32),
    name: String,
    cache: Rc<RefCell<Cache>>,
    /// How many times it changed.
    changes: i32,
    /// The changes since it was last painted, each with its number and where it was; `None` is everywhere.
    areas: RefCell<Vec<(i32, Option<RectF>)>>,
}

/// Changes told one by one: more than these between two paints are joined.
const AREAS: usize = 8;

impl<D: Draw> Canvas<D> {
    /// A drawing that wants this size, in logical pixels.
    pub fn new(size: (i32, i32), drawing: D) -> Canvas<D> {
        Canvas { drawing, size, name: String::new(), cache: Rc::default(), changes: 0, areas: RefCell::default() }
    }

    /// What it shows, for a screen reader. Without it, it is a decoration and is not told.
    pub fn named(mut self, name: &str) -> Canvas<D> {
        self.name = name.into();
        self
    }

    /// Letters kept together with other drawings of the program.
    pub fn sharing(mut self, cache: Rc<RefCell<Cache>>) -> Canvas<D> {
        self.cache = cache;
        self
    }

    /// The drawing.
    pub fn drawing(&self) -> &D {
        &self.drawing
    }

    /// Changes the drawing, through [`Ui::get_mut`](uui_core::Ui::get_mut), and tells where it looks different: only that is
    /// painted again. `None` is all of it.
    pub fn change<R>(&mut self, area: Option<RectF>, how: impl FnOnce(&mut D) -> R) -> R {
        self.changes = self.changes.wrapping_add(1);
        let areas = self.areas.get_mut();
        if areas.len() == AREAS {
            // the oldest is as new as the next one, and as large as both
            let (_, oldest) = areas.remove(0);
            areas[0].1 = joined(oldest, areas[0].1);
        }
        areas.push((self.changes, area));
        how(&mut self.drawing)
    }

    /// Another size, in logical pixels.
    pub fn resize(&mut self, size: (i32, i32)) {
        self.size = size;
        self.change(None, |_| ());
    }
}

fn joined(a: Option<RectF>, b: Option<RectF>) -> Option<RectF> {
    let (a, b) = (a?, b?);
    Some([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
}

fn scale(env: &Env) -> f64 {
    f64::from(env.scale().raw()) / 65536.0
}

impl<D: Draw> Widget for Canvas<D> {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (cx.px(self.size.0).min(max.0), cx.px(self.size.1).min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, scale) = (cx.rect, scale(cx.env));
        // the tree has asked for all of them already
        self.areas.borrow_mut().clear();
        let Ok(mut cache) = self.cache.try_borrow_mut() else { return };
        upright(cx.target, r, |t| {
            let clip = t.clip();
            t.set_clip(intersect(clip, r));
            let mut p = Painter::new(t, &mut cache);
            p.transform(Matrix::new(scale, 0.0, 0.0, scale, r[0].into(), r[1].into()));
            self.drawing.draw(&mut p, (f64::from(r[2] - r[0]) / scale, f64::from(r[3] - r[1]) / scale));
            drop(p);
            t.set_clip(clip);
        });
    }

    fn painted(&self) -> Option<i32> {
        Some(self.changes)
    }

    fn changed(&self, env: &Env, r: Rect, painted: i32) -> Option<Rect> {
        let areas = self.areas.borrow();
        let mut news = areas.iter().filter(|a| a.0.wrapping_sub(painted) > 0).map(|a| a.1);
        // the app may have changed it without a word
        let area = news.next()?;
        let [left, top, right, bottom] = news.fold(area, joined)?;
        let scale = scale(env);
        // with the pixels it only touches
        let low = |v: f64| ((v * scale) as i32).saturating_sub(1);
        let high = |v: f64| ((v * scale) as i32).saturating_add(2);
        let (left, right) = if env.is_rtl() {
            (r[2].saturating_sub(high(right)), r[2].saturating_sub(low(left)))
        } else {
            (r[0].saturating_add(low(left)), r[0].saturating_add(high(right)))
        };
        Some(intersect(r, [left, r[1].saturating_add(low(top)), right, r[1].saturating_add(high(bottom))]))
    }

    fn access(&self) -> Access {
        if self.name.is_empty() { Access::default() } else { Access::new(Role::Image, &self.name) }
    }
}
