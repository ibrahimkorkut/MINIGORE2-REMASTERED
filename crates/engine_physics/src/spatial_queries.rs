//! Ultra-fast 2D XZ uniform spatial hash grid for O(1) swarm neighbor lookups.

use glam::Vec2;
use std::collections::HashMap;

/// 2D uniform spatial hash grid indexed by `(cell_x, cell_z)`.
/// Designed to reuse allocated cell buffers across frames for 300+ active enemies.
#[derive(Debug, Clone)]
pub struct SpatialGrid {
    cell_size: f32,
    inv_cell_size: f32,
    cells: HashMap<(i32, i32), Vec<(u32, Vec2)>>,
    active_keys: Vec<(i32, i32)>,
}

impl Default for SpatialGrid {
    fn default() -> Self {
        Self::new(2.5)
    }
}

impl SpatialGrid {
    /// Creates a spatial grid with the given world-space cell edge length.
    pub fn new(cell_size: f32) -> Self {
        let cell_size = cell_size.max(0.25);
        Self {
            cell_size,
            inv_cell_size: 1.0 / cell_size,
            cells: HashMap::with_capacity(512),
            active_keys: Vec::with_capacity(512),
        }
    }

    pub fn cell_size(&self) -> f32 {
        self.cell_size
    }

    /// Clears all inserted entries while retaining allocated bucket capacity.
    pub fn clear(&mut self) {
        for key in self.active_keys.drain(..) {
            if let Some(bucket) = self.cells.get_mut(&key) {
                bucket.clear();
            }
        }
    }

    #[inline]
    fn cell_coords(&self, pos_xz: Vec2) -> (i32, i32) {
        (
            (pos_xz.x * self.inv_cell_size).floor() as i32,
            (pos_xz.y * self.inv_cell_size).floor() as i32,
        )
    }

    /// Inserts entity `id` at 2D world XZ position `pos_xz`.
    #[inline]
    pub fn insert(&mut self, id: u32, pos_xz: Vec2) {
        let key = self.cell_coords(pos_xz);
        let bucket = self.cells.entry(key).or_insert_with(|| Vec::with_capacity(8));
        if bucket.is_empty() {
            self.active_keys.push(key);
        }
        bucket.push((id, pos_xz));
    }

    /// Appends all entity IDs within `radius` of `pos_xz` into `out`.
    pub fn query_radius(&self, pos_xz: Vec2, radius: f32, out: &mut Vec<u32>) {
        out.clear();
        if radius <= 0.0 {
            return;
        }
        let r2 = radius * radius;
        let min_cx = ((pos_xz.x - radius) * self.inv_cell_size).floor() as i32;
        let max_cx = ((pos_xz.x + radius) * self.inv_cell_size).floor() as i32;
        let min_cz = ((pos_xz.y - radius) * self.inv_cell_size).floor() as i32;
        let max_cz = ((pos_xz.y + radius) * self.inv_cell_size).floor() as i32;

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                if let Some(bucket) = self.cells.get(&(cx, cz)) {
                    for &(id, p) in bucket {
                        if p.distance_squared(pos_xz) <= r2 {
                            out.push(id);
                        }
                    }
                }
            }
        }
    }

    /// Appends `(id, pos_xz)` pairs within `radius` of `pos_xz` into `out`.
    pub fn query_radius_with_positions(&self, pos_xz: Vec2, radius: f32, out: &mut Vec<(u32, Vec2)>) {
        out.clear();
        if radius <= 0.0 {
            return;
        }
        let r2 = radius * radius;
        let min_cx = ((pos_xz.x - radius) * self.inv_cell_size).floor() as i32;
        let max_cx = ((pos_xz.x + radius) * self.inv_cell_size).floor() as i32;
        let min_cz = ((pos_xz.y - radius) * self.inv_cell_size).floor() as i32;
        let max_cz = ((pos_xz.y + radius) * self.inv_cell_size).floor() as i32;

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                if let Some(bucket) = self.cells.get(&(cx, cz)) {
                    for &(id, p) in bucket {
                        if p.distance_squared(pos_xz) <= r2 {
                            out.push((id, p));
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spatial_grid_finds_neighbors_and_reuses_memory() {
        let mut grid = SpatialGrid::new(2.0);
        for i in 0..350u32 {
            let angle = (i as f32) * 0.17;
            let dist = ((i % 25) as f32) * 0.6;
            grid.insert(i, Vec2::new(angle.cos() * dist, angle.sin() * dist));
        }

        let mut results = Vec::new();
        grid.query_radius(Vec2::ZERO, 1.5, &mut results);
        assert!(!results.is_empty());
        assert!(results.contains(&0));

        grid.clear();
        grid.insert(999, Vec2::new(10.0, 10.0));
        grid.query_radius(Vec2::ZERO, 1.5, &mut results);
        assert!(results.is_empty());
        grid.query_radius(Vec2::new(10.5, 10.0), 1.0, &mut results);
        assert_eq!(results, vec![999]);
    }
}
