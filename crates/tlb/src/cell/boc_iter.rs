use std::collections::HashSet;
use std::ops::Deref;

use crate::Cell;
use crate::cell::iter::Frame;

/// Iterator over a Cell DAG that yields cells in an order suitable for
/// [Bag of Cells](https://docs.ton.org/blockchain-basics/primitives/serialization/boc#serialization)
/// serialization.
///
/// For `R → [A, B], A → [C], B → [D]` the iterator yields
/// `D, C, B, A, R`. Reversed: `R, A, B, C, D` — a valid topological order.
///
/// # Shared cells
///
/// A cell is yielded once per reference to it, but its descendants are traversed
/// only once, so iteration is linear in the number of references of the DAG.
///
/// # Multi-root
///
/// [`Self::from_roots`] processes roots left-to-right (so the first root's
/// subtree is drained first).
#[derive(Debug, Clone)]
pub struct BagOfCellsIter<'a> {
    stack: Vec<Frame<'a>>,
    visited: HashSet<*const Cell>,
}

impl<'a> BagOfCellsIter<'a> {
    #[inline]
    pub(crate) fn from_roots<T>(roots: &'a [T]) -> Self
    where
        T: AsRef<Cell>,
    {
        let stack = roots
            .iter()
            .rev()
            .map(AsRef::as_ref)
            .map(Frame::Emit)
            .chain(roots.iter().rev().map(AsRef::as_ref).map(Frame::Visit))
            .collect();

        Self {
            stack,
            visited: HashSet::new(),
        }
    }
}

impl<'a> Iterator for BagOfCellsIter<'a> {
    type Item = &'a Cell;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(frame) = self.stack.pop() {
            match frame {
                Frame::Visit(cell) => {
                    if self.visited.insert(cell) {
                        self.stack.extend(
                            cell.references
                                .iter()
                                .map(Deref::deref)
                                .map(Frame::Emit)
                                .chain(cell.references.iter().map(Deref::deref).map(Frame::Visit)),
                        );
                    }
                }
                Frame::Emit(cell) => return Some(cell),
            };
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::tests::*;

    #[test]
    fn iter_tree_descendants_before_ancestors() {
        let root = make_tree();

        let order: Vec<u8> = BagOfCellsIter::from_roots(&[root]).map(cell_name).collect();

        assert_eq!(order, vec![b'D', b'C', b'B', b'A', b'R']);
    }

    #[test]
    fn iter_dag_shared_cells_twice() {
        let root = make_dag();

        let order: Vec<u8> = BagOfCellsIter::from_roots(&[root]).map(cell_name).collect();

        assert_eq!(order, vec![b'C', b'C', b'B', b'A', b'R']);
    }

    #[test]
    fn iter_multi_root_descendants_before_ancestors() {
        let c = make_cell(b'C', vec![]);
        let a = make_cell(b'A', vec![c.clone()]);
        let b = make_cell(b'B', vec![c]);
        let roots = vec![a, b];

        let order: Vec<u8> = BagOfCellsIter::from_roots(&roots).map(cell_name).collect();

        assert_eq!(order, vec![b'C', b'C', b'A', b'B']);
    }

    #[test]
    fn iter_multi_root_child_is_root() {
        let b = make_cell(b'B', vec![]);
        let a = make_cell(b'A', vec![b.clone()]);
        let roots = vec![a, b];

        let order: Vec<u8> = BagOfCellsIter::from_roots(&roots).map(cell_name).collect();

        assert_eq!(order, vec![b'B', b'A', b'B']);
    }
}
