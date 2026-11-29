use bevy::platform::collections::HashSet;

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

    pub fn add(&self, other: &GridPoint) -> GridPoint {
        GridPoint {
            x: (self.x + other.x).clamp(0, 10),
            y: (self.y + other.y).clamp(0, 10),
        }
    }

    pub fn nearby_points(&self) -> Vec<GridPoint> {
        let nearby = vec![
            self.add(&GridPoint::new(-1, 0)),
            self.add(&GridPoint::new(0, -1)),
            self.add(&GridPoint::new(1, 0)),
            self.add(&GridPoint::new(0, 1)),
        ];

        let mut seen = HashSet::new();

        nearby
            .into_iter()
            .filter(|point| seen.insert((point.x, point.y)))
            .filter(|point| self.x != point.x || self.y != point.y)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearby_points_are_deduplicated_at_origin() {
        let origin_point = GridPoint::new(0, 0);

        let nearby = origin_point.nearby_points();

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

        let nearby = origin_point.nearby_points();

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
