use sceno::Vec2;

use super::{Column, GroundSource};

/// Ground as a table of heights.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeightGrid {
    pub origin: Vec2,
    pub cell: f32,
    pub across: u32,
    /// Row by row, `across` to a row.
    pub columns: Vec<Option<Column>>,
}

impl HeightGrid {
    /// Reads any ground into a table.
    pub fn of(ground: &dyn GroundSource) -> Self {
        let size = ground.size();
        Self {
            origin: ground.origin(),
            cell: ground.cell(),
            across: size.0,
            columns: cells(size)
                .map(|(column, row)| ground.column(column, row))
                .collect(),
        }
    }

    /// Heights worked out from the middle of each cell.
    pub fn from_fn(
        origin: Vec2,
        cell: f32,
        size: (u32, u32),
        height: impl Fn(Vec2) -> f32,
    ) -> Self {
        let middle = |index: u32, from: f32| from + (index as f32 + 0.5) * cell;
        let columns = cells(size)
            .map(|(column, row)| {
                let at = Vec2::new(middle(column, origin.x), middle(row, origin.y));
                Some(Column {
                    height: height(at),
                    material: 0,
                })
            })
            .collect();
        Self {
            origin,
            cell,
            across: size.0,
            columns,
        }
    }

    pub(super) fn at(&self, column: i64, row: i64) -> Option<Column> {
        let (across, down) = self.size();
        let inside =
            (0..i64::from(across)).contains(&column) && (0..i64::from(down)).contains(&row);
        inside
            .then(|| self.columns[row as usize * across as usize + column as usize])
            .flatten()
    }

    /// The height of the ground at a point.
    pub fn height(&self, at: Vec2) -> Option<f32> {
        let index = |at: f32, from: f32| ((at - from) / self.cell).floor() as i64;
        let (column, row) = (index(at.x, self.origin.x), index(at.y, self.origin.y));
        Some(self.at(column, row)?.height)
    }
}

fn cells((across, down): (u32, u32)) -> impl Iterator<Item = (u32, u32)> {
    (0..down).flat_map(move |row| (0..across).map(move |column| (column, row)))
}

impl GroundSource for HeightGrid {
    fn origin(&self) -> Vec2 {
        self.origin
    }

    fn cell(&self) -> f32 {
        self.cell
    }

    fn size(&self) -> (u32, u32) {
        let across = self.across.max(1) as usize;
        (self.across, (self.columns.len() / across) as u32)
    }

    fn column(&self, across: u32, down: u32) -> Option<Column> {
        self.at(i64::from(across), i64::from(down))
    }
}
