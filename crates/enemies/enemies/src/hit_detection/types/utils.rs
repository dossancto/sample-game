use aim_grid_gateway::utils::grid_point::GridPoint;
use rand::RngExt;

/// Get a random position to move the enemy over the grid
pub(crate) fn get_random_position_to_move() -> GridPoint {
    // I think this is not the best way of doing random,
    // it don't seems to random to me.
    // But that's ok for now
    let num = rand::rng().random_range(0..4);

    if num == 0 {
        return GridPoint {
            x: 1,
            ..Default::default()
        };
    }

    if num == 1 {
        return GridPoint {
            x: -1,
            ..Default::default()
        };
    }

    if num == 2 {
        return GridPoint {
            y: 1,
            ..Default::default()
        };
    }

    GridPoint {
        y: -1,
        ..Default::default()
    }
}
