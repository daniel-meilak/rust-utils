use crate::point::Point;
use std::fmt::{self, Display, Formatter};
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    columns: Vec<Vec<T>>,
    height: usize,
}

impl<T> Grid<T> {
    pub fn from_rows(rows: Vec<Vec<T>>) -> Result<Self, &'static str> {
        let width = rows.first().map_or(0, Vec::len);

        if rows.iter().any(|row| row.len() != width) {
            return Err("grid rows must have equal lengths");
        }

        let height = rows.len();
        let mut columns: Vec<Vec<T>> = (0..width).map(|_| Vec::with_capacity(height)).collect();

        for row in rows {
            for (column, value) in columns.iter_mut().zip(row) {
                column.push(value);
            }
        }

        Ok(Self { columns, height })
    }

    pub fn width(&self) -> usize {
        self.columns.len()
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, point: Point<usize>) -> Option<&T> {
        self.columns.get(point.x)?.get(point.y)
    }

    pub fn get_mut(&mut self, point: Point<usize>) -> Option<&mut T> {
        self.columns.get_mut(point.x)?.get_mut(point.y)
    }
}

impl<T: Clone> Grid<T> {
    pub fn new(width: usize, height: usize, value: T) -> Self {
        Self {
            columns: vec![vec![value; height]; width],
            height,
        }
    }
}

impl<T> AsRef<[Vec<T>]> for Grid<T> {
    fn as_ref(&self) -> &[Vec<T>] {
        &self.columns
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        for y in 0..self.height {
            if y > 0 {
                writeln!(f)?;
            }
            write!(f, "[")?;
            for (x, column) in self.columns.iter().enumerate() {
                if x > 0 {
                    write!(f, ",")?;
                }
                write!(f, "{}", column[y])?;
            }
            write!(f, "]")?;
        }
        Ok(())
    }
}

impl<T> Index<usize> for Grid<T> {
    type Output = [T];

    fn index(&self, index: usize) -> &Self::Output {
        &self.columns[index]
    }
}

impl<T> IndexMut<usize> for Grid<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.columns[index]
    }
}

impl<T> Index<Point<usize>> for Grid<T> {
    type Output = T;

    fn index(&self, point: Point<usize>) -> &Self::Output {
        &self.columns[point.x][point.y]
    }
}

impl<T> IndexMut<Point<usize>> for Grid<T> {
    fn index_mut(&mut self, point: Point<usize>) -> &mut Self::Output {
        &mut self.columns[point.x][point.y]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::{sum_column, sum_row};

    #[test]
    fn grid_sizing() {
        let grid = Grid::new(3, 2, '.');
        assert_eq!((grid.width(), grid.height()), (3, 2));
    }

    #[test]
    fn index_with_coordinates() {
        let grid = Grid::new(1, 1, '.');
        assert_eq!(grid[0][0], '.');
    }

    #[test]
    fn index_with_point() {
        let p = Point::new(0, 0);
        let grid = Grid::new(1, 1, '.');
        assert_eq!(grid[p], '.');
    }

    #[test]
    fn checked_access() {
        let point_in = Point::new(0,0);
        let point_out = Point::new(1, 1);
        let grid = Grid::new(1, 1, 0);
        assert_eq!(grid.get(point_in), Some(&0));
        assert_eq!(grid.get(point_out), None);
    }

    #[test]
    fn grid_mutation() {
        let p = Point::new(0,0);
        let mut grid = Grid::new(1, 1, 0);
        assert_eq!(grid[p], 0);

        *grid.get_mut(p).unwrap() = 5;
        assert_eq!(grid[p], 5);
    }

    #[test]
    fn construction_from_rows() {
        let grid = Grid::from_rows(vec![vec![1, 2, 3], vec![4, 5, 6]]).unwrap();
        assert_eq!((grid.width(), grid.height()), (3, 2));
        assert_eq!(grid[2][1], 6);
    }

    #[test]
    fn grid_rows_must_be_same_length() {
        assert!(Grid::from_rows(vec![vec![1], vec![2, 3]]).is_err());
    }

    #[test]
    fn display_grid() {
        let grid = Grid::from_rows(vec![vec!['a', 'b', 'c'], vec!['d', 'e', 'f']]).unwrap();
        assert_eq!(grid.to_string(), "[a,b,c]\n[d,e,f]");
        assert_eq!(Grid::new(0, 2, 0).to_string(), "[]\n[]");
        assert_eq!(Grid::new(3, 0, 0).to_string(), "");
    }

    #[test]
    fn empty_dimensions() {
        let empty: Grid<i32> = Grid::from_rows(vec![]).unwrap();
        assert_eq!((empty.width(), empty.height()), (0, 0));

        let no_rows = Grid::new(3, 0, 0);
        assert_eq!((no_rows.width(), no_rows.height()), (3, 0));

        let no_columns = Grid::new(0, 2, 0);
        assert_eq!((no_columns.width(), no_columns.height()), (0, 2));
    }

    #[test]
    #[should_panic]
    fn point_index_out_of_bounds() {
        let grid = Grid::new(3, 2, 0);
        let _ = grid[Point::new(3, 0)];
    }
}
