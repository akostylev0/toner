use std::ops::Deref;

use crate::Cell;

#[derive(Debug, Clone)]
pub enum Frame<'a> {
    Visit(&'a Cell),
    Emit(&'a Cell),
}

/// DFS post-order iterator over a Cell DAG.
///
/// Each cell is yielded **after all of its descendants**, with children
/// visited left-to-right. For `R → [A, B], A → [C], B → [D]` this yields
/// `C, A, D, B, R`.
#[derive(Debug, Clone)]
pub struct CellIter<'a> {
    stack: Vec<Frame<'a>>,
}

impl<'a> CellIter<'a> {
    #[inline]
    pub(super) fn new(root: &'a Cell) -> Self {
        Self {
            stack: vec![Frame::Visit(root)],
        }
    }
}

impl<'a> Iterator for CellIter<'a> {
    type Item = &'a Cell;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(frame) = self.stack.pop() {
            match frame {
                Frame::Visit(cell) => {
                    self.stack.push(Frame::Emit(cell));
                    self.stack.extend(
                        cell.references
                            .iter()
                            .rev()
                            .map(Deref::deref)
                            .map(Frame::Visit),
                    );
                }
                Frame::Emit(cell) => return Some(cell),
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::tests::*;

    #[test]
    fn iter_tree_post_order_left_to_right() {
        let root = make_tree();

        let order: Vec<u8> = CellIter::new(&root).map(cell_name).collect();

        assert_eq!(order, vec![b'C', b'A', b'D', b'B', b'R']);
    }

    #[test]
    fn iter_dag_shared_cells_twice() {
        let root = make_dag();

        let order: Vec<u8> = CellIter::new(&root).map(cell_name).collect();

        assert_eq!(order, vec![b'C', b'A', b'C', b'B', b'R']);
    }
}
