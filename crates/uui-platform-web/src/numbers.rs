// SPDX-License-Identifier: MPL-2.0

//! Numbers for the components told to the page.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use uui_core::{AccessNode, NodeId};

/// A number for each component told to the page, by the tree it is in: `K` says which one, when a page has
/// many. The page keeps the element of a component while it lives, so a number is
/// never given twice.
#[derive(Debug)]
pub struct Numbers<K> {
    all: HashMap<(K, NodeId), u32>,
    last: u32,
}

impl<K> Default for Numbers<K> {
    fn default() -> Numbers<K> {
        Numbers { all: HashMap::new(), last: 0 }
    }
}

impl<K: Copy + Eq + Hash> Numbers<K> {
    /// Components that are not told any more and still have a number, at most: a menu
    /// opened again and again has new ones each time.
    const OLD: usize = 1024;

    /// The number of a component; from 1.
    pub fn of(&mut self, tree: K, node: NodeId) -> u32 {
        *self.all.entry((tree, node)).or_insert_with(|| {
            self.last += 1;
            self.last
        })
    }

    /// A tree is gone, with all that was in it.
    pub fn gone(&mut self, tree: K) {
        self.all.retain(|(t, _), _| *t != tree);
    }

    /// How many components have a number.
    pub fn len(&self) -> usize {
        self.all.len()
    }

    /// No component has one.
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// Forgets those of a tree that are not in it any more, when there are many.
    pub(crate) fn tidy(&mut self, tree: K, nodes: &[AccessNode]) {
        if self.all.len() > Self::OLD + nodes.len() && self.all.keys().filter(|(t, _)| *t == tree).count() > Self::OLD + nodes.len() {
            let told: HashSet<NodeId> = nodes.iter().map(|n| n.id).collect();
            self.all.retain(|(t, node), _| *t != tree || told.contains(node));
        }
    }
}
