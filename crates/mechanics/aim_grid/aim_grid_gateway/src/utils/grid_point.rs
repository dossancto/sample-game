use bevy::platform::collections::HashSet;

use crate::components::configuration::GameCellGrid;

#[derive(Clone)]
pub struct GridPoint {
    pub x: i16,
    pub y: i16,
}

impl Default for GridPoint {
    fn default() -> Self {
        GridPoint { x: 0, y: 0 }
    }
}

impl GridPoint {
    pub fn new(x: i16, y: i16) -> Self {
        GridPoint { x, y }
    }

    pub fn add(&self, other: &GridPoint, config: &GameCellGrid) -> GridPoint {
        GridPoint {
            x: (self.x + other.x).clamp(0, config.width as i16 - 1),
            y: (self.y + other.y).clamp(0, config.height as i16 - 1),
        }
    }

    pub fn add_mut(&mut self, other: &GridPoint, config: &GameCellGrid) {
        let new = self.add(other, config);

        self.x = new.x;
        self.y = new.y;
    }

    pub fn nearby_points(&self, config: &GameCellGrid) -> Vec<GridPoint> {
        let nearby = vec![
            self.add(&GridPoint::new(-1, 0), config),
            self.add(&GridPoint::new(0, -1), config),
            self.add(&GridPoint::new(1, 0), config),
            self.add(&GridPoint::new(0, 1), config),
        ];

        let mut seen = HashSet::new();

        nearby
            .into_iter()
            .filter(|point| seen.insert((point.x, point.y)))
            .filter(|point| self.x != point.x || self.y != point.y)
            .collect()
    }

    pub fn equal(&self, other: &GridPoint) -> bool {
        self.x == other.x && self.y == other.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearby_points_are_deduplicated_at_origin() {
        let origin_point = GridPoint::new(0, 0);
        let config = GameCellGrid::default();

        let nearby = origin_point.nearby_points(&config);

        assert_eq!(nearby.len(), 3);

        assert_eq!(
            nearby
                .iter()
                .filter(|point| point.x == 0 && point.y == 0)
                .count(),
            1
        );
    }

    #[test]
    fn it_works() {
        let origin_point = GridPoint::new(2, 1);
        let config = GameCellGrid::default();

        let nearby = origin_point.nearby_points(&config);

        assert_eq!(nearby[0].x, 1);
        assert_eq!(nearby[0].y, 1);

        assert_eq!(nearby[1].x, 2);
        assert_eq!(nearby[1].y, 0);

        assert_eq!(nearby[2].x, 3);
        assert_eq!(nearby[2].y, 1);

        assert_eq!(nearby[3].x, 2);
        assert_eq!(nearby[3].y, 2);
    }
}
