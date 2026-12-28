// SPDX-License-Identifier: MPL-2.0

//! A column of the grid.

use alloc::boxed::Box;
use alloc::string::String;
use core::cmp::Ordering;

use uui_core::Align;

use crate::value::{Formats, CellValue};

/// What the cells of a column hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnKind {
    /// Text.
    #[default]
    Text,
    /// Numbers, aligned to the end.
    Number,
    /// Days.
    Date,
    /// Yes or no, as a mark for yes in the middle.
    Check,
}

/// The side where a column stays while the others scroll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixed {
    /// Before the others.
    Start,
    /// After them.
    End,
}

type Display = Box<dyn Fn(&CellValue<'_>) -> String>;
pub(crate) type Compare = dyn Fn(&CellValue<'_>, &CellValue<'_>) -> Ordering;

/// A column. Measures are in logical pixels.
pub struct GridColumn {
    /// Header text.
    pub title: String,
    /// What its cells hold.
    pub kind: ColumnKind,
    /// Its width; with a share of what is left, the least it has.
    pub width: i32,
    /// Its share of the room the columns leave; 0 keeps the width.
    pub fill: u16,
    /// Where it stays while the others scroll.
    pub fixed: Option<Fixed>,
    /// Alignment of the header and of the cells; `None` is that of the kind.
    pub align: Option<Align>,
    /// The user can change its width, where the grid allows it.
    pub resizable: bool,
    /// The user can sort by it, where the grid allows it.
    pub sortable: bool,
    /// It is in the row of filters and in what is searched.
    pub filterable: bool,
    /// The user can put it in another place, where the grid allows it.
    pub movable: bool,
    /// The user can group by it, where the grid allows it.
    pub groupable: bool,
    /// Places after the point of its numbers; `None` writes those each one has.
    pub decimals: Option<u8>,
    /// Its numbers have a mark between each three digits.
    pub grouped: bool,
    pub(crate) limits: (i32, i32),
    pub(crate) display: Option<Display>,
    pub(crate) order: Option<Box<Compare>>,
}

/// Width of a column that says none, as in our `data-grid`.
const WIDTH: i32 = 150;
/// Narrowest column (our choice).
const NARROWEST: i32 = 24;

impl GridColumn {
    /// A column of text.
    pub fn new(title: &str) -> GridColumn {
        GridColumn {
            title: title.into(),
            kind: ColumnKind::Text,
            width: WIDTH,
            fill: 0,
            fixed: None,
            align: None,
            resizable: true,
            sortable: true,
            filterable: true,
            movable: true,
            groupable: true,
            decimals: None,
            grouped: false,
            limits: (NARROWEST, i32::MAX),
            display: None,
            order: None,
        }
    }

    /// A column of numbers with these places after the point, and a mark between each three digits.
    pub fn number(title: &str, decimals: u8) -> GridColumn {
        GridColumn { kind: ColumnKind::Number, decimals: Some(decimals), grouped: true, ..GridColumn::new(title) }
    }

    /// A column of days.
    pub fn date(title: &str) -> GridColumn {
        GridColumn { kind: ColumnKind::Date, ..GridColumn::new(title) }
    }

    /// A column of yes or no.
    pub fn check(title: &str) -> GridColumn {
        GridColumn { kind: ColumnKind::Check, ..GridColumn::new(title) }
    }

    /// Its width.
    pub fn width(mut self, width: i32) -> GridColumn {
        self.width = width;
        self
    }

    /// Takes a share of the room that is left, and never less than its width.
    pub fn fill(mut self, share: u16) -> GridColumn {
        self.fill = share;
        self
    }

    /// Narrowest and widest the user can make it.
    pub fn limits(mut self, least: i32, most: i32) -> GridColumn {
        self.limits = (least.max(NARROWEST), most.max(least).max(NARROWEST));
        self
    }

    /// Stays at a side while the others scroll.
    pub fn fixed(mut self, side: Fixed) -> GridColumn {
        self.fixed = Some(side);
        self
    }

    /// Alignment of the header and of the cells.
    pub fn align(mut self, align: Align) -> GridColumn {
        self.align = Some(align);
        self
    }

    /// Whether the user can change its width.
    pub fn resizable(mut self, on: bool) -> GridColumn {
        self.resizable = on;
        self
    }

    /// Whether the user can sort by it.
    pub fn sortable(mut self, on: bool) -> GridColumn {
        self.sortable = on;
        self
    }

    /// Whether it is in the row of filters and in what is searched.
    pub fn filterable(mut self, on: bool) -> GridColumn {
        self.filterable = on;
        self
    }

    /// Whether the user can put it in another place. Others can still go to one side of it or the other.
    pub fn movable(mut self, on: bool) -> GridColumn {
        self.movable = on;
        self
    }

    /// Whether the user can group by it.
    pub fn groupable(mut self, on: bool) -> GridColumn {
        self.groupable = on;
        self
    }

    /// Sorts its values another way, from the smallest to the largest. Cells without a value are not asked: they come first.
    pub fn ordered(mut self, compare: impl Fn(&CellValue<'_>, &CellValue<'_>) -> Ordering + 'static) -> GridColumn {
        self.order = Some(Box::new(compare));
        self
    }

    /// Writes its values another way. An empty value and one that has not come are not asked.
    pub fn display(mut self, write: impl Fn(&CellValue<'_>) -> String + 'static) -> GridColumn {
        self.display = Some(Box::new(write));
        self
    }

    pub(crate) fn compares(&self) -> Option<&Compare> {
        self.order.as_deref()
    }

    /// What it shows is not what the text of a cell says.
    pub(crate) fn writes(&self) -> bool {
        self.display.is_some()
    }

    /// The width inside the limits.
    pub(crate) fn wide(&self) -> i32 {
        self.within(self.width)
    }

    pub(crate) fn within(&self, width: i32) -> i32 {
        width.clamp(self.limits.0, self.limits.1)
    }

    pub(crate) fn aligned(&self) -> Align {
        self.align.unwrap_or(match self.kind {
            ColumnKind::Number => Align::End,
            ColumnKind::Check => Align::Centre,
            ColumnKind::Text | ColumnKind::Date => Align::Start,
        })
    }

    /// A yes or no that is drawn as a mark, and only told as a text.
    pub(crate) fn marks(&self, value: &CellValue<'_>) -> Option<bool> {
        match value {
            CellValue::Bool(on) if self.kind == ColumnKind::Check && self.display.is_none() => Some(*on),
            _ => None,
        }
    }

    pub(crate) fn text(&self, formats: &Formats, value: &CellValue<'_>) -> String {
        match &self.display {
            Some(write) if !matches!(value, CellValue::Empty | CellValue::Pending) => write(value),
            _ => formats.write(value, self.decimals, self.grouped).into_owned(),
        }
    }
}
