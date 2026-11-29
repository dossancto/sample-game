use aim_grid_gateway::{components::configuration::GridCell, trigger::hit::HitCellEvent};
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(grid_react_to_shot);

    app.add_systems(FixedUpdate, process_animation);
}

#[derive(Component)]
pub struct GridCellHitAnimation {
    pub timer: Timer,
}

impl GridCellHitAnimation {
    pub fn new(duration: f32) -> Self {
        Self {
            timer: Timer::from_seconds(duration, TimerMode::Once),
        }
    }

    pub fn reset(&mut self) {
        self.timer.reset();
    }
}

impl Default for GridCellHitAnimation {
    fn default() -> Self {
        Self::new(0.2)
    }
}

fn grid_react_to_shot(
    on: On<HitCellEvent>,
    mut cells: Query<(Entity, &GridCell, Option<&mut GridCellHitAnimation>)>,
    mut commands: Commands,
) {
    let target_cell = cells.iter_mut().find(|cell| {
        cell.1.row == on.grid_point.y as usize && cell.1.col == on.grid_point.x as usize
    });

    let Some((entity, _, animation)) = target_cell else {
        warn!(
            "No cell found for the hit event at ({}, {})",
            on.grid_point.x, on.grid_point.y
        );
        return;
    };

    if let Some(mut anim) = animation {
        anim.reset();
    } else {
        commands
            .entity(entity)
            .insert_if_new(GridCellHitAnimation::default());
    }
}

fn process_animation(
    cells: Query<(Entity, &mut BackgroundColor, &mut GridCellHitAnimation)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for cell in cells {
        let (entity, mut background, mut animation) = cell.into();

        animation.timer.tick(time.delta());

        let remaining = animation.timer.fraction_remaining();

        let smoothed = parametric(remaining);

        background.0 = Color::srgba(1.0, 0.0, 0.0, smoothed.clamp(0., 0.5));

        if animation.timer.is_finished() {
            commands.entity(entity).remove::<GridCellHitAnimation>();
            background.0 = Color::srgba(1.0, 0.0, 0.0, 0.);
        }
    }
}

fn parametric(t: f32) -> f32 {
    let sqr = t * t;

    sqr / (2.0 * (sqr - t) + 1.)
}
