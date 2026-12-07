//! Tools › Merge Generalizations (Ctrl+Alt+S): the generalizations that point at the selected box
//! become one rectilinear tree. Each one leaves the top of its sub-class, rises to a common bus
//! line halfway between the super-class and the highest sub-class, and joins the others under the
//! middle of the super-class. A port of StarUML's "Merge Generalizations" extension
//! (github.com/niklauslee/staruml-merge-generalizations, main.js; MIT), with two of its slips fixed:
//! it sorts the sub-classes' tops as text, so "100" comes before "90", and it takes `left +
//! right / 2` for a sub-class's middle.

use crate::app::App;
use crate::model::Eid;
use crate::views::{self, node_rect, P};
use serde_json::json;

impl App {
    /// The generalization lines in the current diagram whose head is this box (getGeneralizations).
    pub fn generalizations_into(&self, v: Eid) -> Vec<Eid> {
        let Some(d) = self.diagram else { return vec![] };
        self.repo
            .list(d, "ownedViews")
            .into_iter()
            .filter(|e| self.repo.alive(*e) && self.repo.ty(*e) == "UMLGeneralizationView" && self.repo.refd(*e, "head") == Some(v) && self.repo.refd(*e, "tail").is_some())
            .collect()
    }

    /// Merge the generalizations of the first selected box, as one undo step; a toast when nothing
    /// is selected or nothing points at it (handleMerge).
    pub fn merge_generalizations(&mut self) {
        let Some(v) = self.selection.first().copied().filter(|v| self.repo.alive(*v) && views::is_node(&self.repo, *v)) else {
            self.toast("Nothing selected.");
            return;
        };
        let gens = self.generalizations_into(v);
        if gens.is_empty() {
            self.toast("No generalizations to merge.");
            return;
        }
        let b = node_rect(&self.repo, v);
        let tails: Vec<_> = gens.iter().map(|e| node_rect(&self.repo, self.repo.refd(*e, "tail").unwrap())).collect();
        let top = tails.iter().map(|t| t.y).fold(f64::INFINITY, f64::min);
        let x = (b.x + b.w / 2.0).round();
        let y1 = (b.y + b.h).round();
        let y2 = ((top + b.y + b.h + 15.0) / 2.0).round();
        self.change(|a| {
            for (e, t) in gens.iter().zip(&tails) {
                // rectilinear (EdgeView.LS_RECTILINEAR)
                a.repo.set(*e, "lineStyle", json!(0));
                let tx = (t.x + t.w / 2.0).round();
                let pts = [P { x: tx, y: t.y.round() }, P { x: tx, y: y2 }, P { x, y: y2 }, P { x, y: y1 }];
                a.repo.set(*e, "points", json!(views::format_points(&pts)));
            }
        });
    }
}
