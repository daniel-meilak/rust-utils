use crate::point::Point;
use std::fmt::{self, Display, Formatter};
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    values: Vec<T>,
    width: usize,
    height: usize,
}

impl<T> Grid<T> {
    pub fn from_rows(rows: Vec<Vec<T>>) -> Result<Self, &'static str> {
        let width = rows.first().map_or(0, Vec::len);

        if rows.iter().any(|row| row.len() != width) {
            return Err("grid rows must have equal lengths");
        }

        let height = rows.len();
        let len = width.checked_mul(height).ok_or("grid dimensions overflow")?;
        let mut values = Vec::with_capacity(len);
        let mut rows: Vec<_> = rows.into_iter().map(Vec::into_iter).collect();

        for _ in 0..width {
            for row in &mut rows {
                values.push(row.next().ok_or("grid rows must have equal lengths")?);
            }
        }

        Ok(Self { values, width, height })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, point: Point<usize>) -> Option<&T> {
        if point.x >= self.width || point.y >= self.height {
            return None;
        }

        self.values.get(point.x * self.height + point.y)
    }

    pub fn get_mut(&mut self, point: Point<usize>) -> Option<&mut T> {
        if point.x >= self.width || point.y >= self.height {
            return None;
        }

        self.values.get_mut(point.x * self.height + point.y)
    }

    pub fn columns(&self) -> Vec<&[T]> {
        (0..self.width).map(|x| &self[x]).collect()
    }
}

impl<T: Clone> Grid<T> {
    pub fn new(width: usize, height: usize, value: T) -> Self {
        let len = width.checked_mul(height).expect("grid dimensions overflow");
        Self {
            values: vec![value; len],
            width,
            height,
        }
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        for y in 0..self.height {
            if y > 0 {
                writeln!(f)?;
            }
            write!(f, "[")?;
            for x in 0..self.width {
                if x > 0 {
                    write!(f, ",")?;
                }
                write!(f, "{}", self[x][y])?;
            }
            write!(f, "]")?;
        }
        Ok(())
    }
}

impl<T> Index<usize> for Grid<T> {
    type Output = [T];

    fn index(&self, index: usize) -> &Self::Output {
        let start = index * self.height;
        &self.values[start..start + self.height]
    }
}

impl<T> IndexMut<usize> for Grid<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        let start = index * self.height;
        &mut self.values[start..start + self.height]
    }
}

impl<T> Index<Point<usize>> for Grid<T> {
    type Output = T;

    fn index(&self, point: Point<usize>) -> &Self::Output {
        &self[point.x][point.y]
    }
}

impl<T> IndexMut<Point<usize>> for Grid<T> {
    fn index_mut(&mut self, point: Point<usize>) -> &mut Self::Output {
        &mut self[point.x][point.y]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let point_in = Point::new(0, 0);
        let point_out = Point::new(1, 1);
        let grid = Grid::new(1, 1, 0);
        assert_eq!(grid.get(point_in), Some(&0));
        assert_eq!(grid.get(point_out), None);
    }

    #[test]
    fn grid_mutation() {
        let p = Point::new(0, 0);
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
