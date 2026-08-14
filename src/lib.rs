mod utils;

use std::fmt;

use wasm_bindgen::prelude::*;

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

/// A single cell in the Game of Life universe.
#[wasm_bindgen]
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Dead = 0,
    Alive = 1,
}

/// A Conway's Game of Life universe backed by a flat cell buffer.
#[wasm_bindgen]
pub struct Universe {
    width: u32,
    height: u32,
    cells: Vec<Cell>,
    next_cells: Vec<Cell>,
}

#[wasm_bindgen]
impl Universe {
    /// Creates a 64×64 universe with a simple repeating seed pattern.
    pub fn new() -> Universe {
        utils::set_panic_hook();

        let width = 64;
        let height = 64;
        let cells = seed_cells(width, height);

        Universe {
            width,
            height,
            next_cells: cells.clone(),
            cells,
        }
    }

    /// Advances the simulation by one generation.
    pub fn tick(&mut self) {
        for row in 0..self.height {
            for col in 0..self.width {
                let idx = self.get_index(row, col);
                let cell = self.cells[idx];
                let live_neighbors = self.live_neighbor_count(row, col);

                self.next_cells[idx] = match (cell, live_neighbors) {
                    // Rule 1: Any live cell with fewer than two live neighbors dies.
                    (Cell::Alive, count) if count < 2 => Cell::Dead,
                    // Rule 2: Any live cell with two or three live neighbors lives.
                    (Cell::Alive, 2) | (Cell::Alive, 3) => Cell::Alive,
                    // Rule 3: Any live cell with more than three live neighbors dies.
                    (Cell::Alive, count) if count > 3 => Cell::Dead,
                    // Rule 4: Any dead cell with exactly three live neighbors becomes alive.
                    (Cell::Dead, 3) => Cell::Alive,
                    (otherwise, _) => otherwise,
                };
            }
        }

        std::mem::swap(&mut self.cells, &mut self.next_cells);
    }

    /// Returns an ASCII-art rendering of the current universe state.
    pub fn render(&self) -> String {
        self.to_string()
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    /// Sets the universe width and resets all cells to dead.
    pub fn set_width(&mut self, width: u32) {
        self.width = width;
        self.reset_cells();
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Sets the universe height and resets all cells to dead.
    pub fn set_height(&mut self, height: u32) {
        self.height = height;
        self.reset_cells();
    }

    /// Returns a pointer to the flat cell buffer for JavaScript interop.
    pub fn cells(&self) -> *const Cell {
        self.cells.as_ptr()
    }

    /// Returns the number of cells in the flat buffer (`width * height`).
    pub fn cells_len(&self) -> usize {
        self.cells.len()
    }
}

impl Default for Universe {
    fn default() -> Self {
        Self::new()
    }
}

impl Universe {
    fn get_index(&self, row: u32, column: u32) -> usize {
        (row * self.width + column) as usize
    }

    fn live_neighbor_count(&self, row: u32, column: u32) -> u8 {
        let mut count = 0;
        for delta_row in [self.height - 1, 0, 1] {
            for delta_col in [self.width - 1, 0, 1] {
                if delta_row == 0 && delta_col == 0 {
                    continue;
                }

                let neighbor_row = (row + delta_row) % self.height;
                let neighbor_col = (column + delta_col) % self.width;
                let idx = self.get_index(neighbor_row, neighbor_col);
                count += self.cells[idx] as u8;
            }
        }
        count
    }

    fn reset_cells(&mut self) {
        let len = (self.width * self.height) as usize;
        self.cells = vec![Cell::Dead; len];
        self.next_cells = vec![Cell::Dead; len];
    }

    /// Returns a slice view of all cells in row-major order.
    pub fn get_cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Sets the given coordinates to alive, leaving all other cells unchanged.
    pub fn set_cells(&mut self, cells: &[(u32, u32)]) {
        for (row, col) in cells {
            let idx = self.get_index(*row, *col);
            self.cells[idx] = Cell::Alive;
        }
    }
}

impl fmt::Display for Universe {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for line in self.cells.chunks(self.width as usize) {
            for &cell in line {
                let symbol = if cell == Cell::Dead { '◻' } else { '◼' };
                write!(f, "{}", symbol)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn seed_cells(width: u32, height: u32) -> Vec<Cell> {
    (0..width * height)
        .map(|i| {
            if i % 2 == 0 || i % 7 == 0 {
                Cell::Alive
            } else {
                Cell::Dead
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spaceship_universe() -> Universe {
        let mut universe = Universe::new();
        universe.set_width(6);
        universe.set_height(6);
        universe.set_cells(&[(1, 2), (2, 3), (3, 1), (3, 2), (3, 3)]);
        universe
    }

    fn expected_spaceship_after_tick() -> Universe {
        let mut universe = Universe::new();
        universe.set_width(6);
        universe.set_height(6);
        universe.set_cells(&[(2, 1), (2, 3), (3, 2), (3, 3), (4, 2)]);
        universe
    }

    #[test]
    fn tick_advances_spaceship() {
        let mut universe = spaceship_universe();
        universe.tick();
        assert_eq!(
            universe.get_cells(),
            expected_spaceship_after_tick().get_cells()
        );
    }

    #[test]
    fn resize_resets_cells_to_dead() {
        let mut universe = Universe::new();
        universe.set_cells(&[(0, 0)]);
        universe.set_width(8);
        assert!(universe.get_cells().iter().all(|cell| *cell == Cell::Dead));
        assert_eq!(universe.cells_len(), 8 * universe.height() as usize);
    }

    #[test]
    fn neighbor_count_wraps_at_edges() {
        let mut universe = Universe::new();
        universe.set_width(3);
        universe.set_height(3);
        universe.set_cells(&[(0, 0), (0, 2), (2, 0), (2, 2)]);

        // Center cell (1, 1) should see all four corner neighbors.
        assert_eq!(universe.live_neighbor_count(1, 1), 4);
    }
}
