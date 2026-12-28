use std::sync::Arc;

use crate::Cell;

use core::fmt::Debug;

use crate::{
    de::CellDeserializeAsOwned,
    ser::{CellSerializeAs, CellSerializeExt, CellSerializeWrapAsExt},
};

#[track_caller]
pub fn assert_store_parse_as_eq<T, As>(value: T, args: <As as CellSerializeAs<T>>::Args)
where
    As: CellSerializeAs<T> + CellDeserializeAsOwned<T, Args = <As as CellSerializeAs<T>>::Args>,
    <As as CellSerializeAs<T>>::Args: Clone,
    T: PartialEq + Debug,
{
    assert_eq!(
        value
            .wrap_as::<As>()
            .to_cell(args.clone())
            .unwrap()
            .parse_fully_as::<T, As>(args)
            .unwrap(),
        value
    )
}

/// Chain of `depth` cells, each referencing the next one twice:
/// `depth + 1` unique cells, but `2^(depth + 1) - 1` when expanded as a tree.
pub fn make_shared_dag(depth: usize) -> Arc<Cell> {
    (0..depth).fold(Arc::default(), |child: Arc<Cell>, _| {
        Arc::new(Cell {
            references: vec![child.clone(), child],
            ..Cell::default()
        })
    })
}
