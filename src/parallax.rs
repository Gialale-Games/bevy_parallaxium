use bevy::prelude::*;

/// Event used to update parallax
#[derive(Message, Debug)]
pub struct ParallaxMoveEvent {
    /// camera translation
    pub translation: Vec2,

    /// camera rotation
    pub rotation: f32,

    pub camera: Entity,
}

impl ParallaxMoveEvent {
    pub fn new(camera: Entity, translation: Vec2, rotation: f32) -> Self {
        Self {
            camera,
            translation,
            rotation,
        }
    }

    pub fn translate(camera: Entity, translation: Vec2) -> Self {
        Self {
            camera,
            translation,
            rotation: 0.0,
        }
    }

    pub fn rotate(camera: Entity, rotation: f32) -> Self {
        Self {
            camera,
            translation: Vec2::ZERO,
            rotation,
        }
    }

    pub fn has_translation(&self) -> bool {
        self.translation != Vec2::ZERO
    }

    pub fn has_right_translation(&self) -> bool {
        self.translation.x > 0.
    }

    pub fn has_left_translation(&self) -> bool {
        self.translation.x < 0.
    }

    pub fn has_up_translation(&self) -> bool {
        self.translation.y > 0.
    }

    pub fn has_down_translation(&self) -> bool {
        self.translation.y < 0.
    }
}

/// Controls which way the camera faces. `Mirrored` flips the view horizontally,
/// as if looking at the scene from behind (along the opposite Z direction).
/// The plugin applies this by driving the sign of the camera's `Transform.scale.x`;
/// never set `scale.x` manually when using `ViewDirection`.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewDirection {
    #[default]
    Normal,
    Mirrored,
}

impl ViewDirection {
    /// The x-axis scale sign corresponding to this direction.
    pub fn scale_x(&self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Mirrored => -1.0,
        }
    }
}

/// Attach to a camera to enable parallax scrolling on its child `ParallaxLayer` entities.
///
/// Implements [`Default`] + [`Clone`], so it can be used (and field-patched) directly in `bsn!`.
#[derive(Component, Clone)]
pub struct ParallaxCamera {
    pub render_layer: u8,
    pub limits: Vec2Limit,
    pub view_direction: ViewDirection,
}

#[derive(Debug, Clone, Copy)]
pub struct Limit {
    pub min: f32,
    pub max: f32,
}

impl Default for Limit {
    fn default() -> Self {
        Self {
            min: f32::NEG_INFINITY,
            max: f32::INFINITY,
        }
    }
}

impl Limit {
    pub fn new(min: f32, max: f32) -> Self {
        Self { min, max }
    }

    pub fn zero_to_infinity() -> Self {
        Self {
            min: 0.,
            max: f32::INFINITY,
        }
    }

    pub fn zero_to(max: f32) -> Self {
        Self { min: 0., max }
    }

    pub fn fix(&self, value: f32) -> f32 {
        value.clamp(self.min, self.max)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Vec2Limit {
    pub x: Limit,
    pub y: Limit,
}

impl Vec2Limit {
    pub fn new(x: Limit, y: Limit) -> Self {
        Self { x, y }
    }

    pub fn fix(&self, vec: Vec2) -> Vec2 {
        Vec2::new(self.x.fix(vec.x), self.y.fix(vec.y))
    }
}

impl Default for Vec2Limit {
    fn default() -> Self {
        Self {
            x: default(),
            y: default(),
        }
    }
}

impl ParallaxCamera {
    pub fn inside_limits(&self, translation: Vec2) -> Vec2 {
        self.limits.fix(translation)
    }

    pub fn new(render_layer: u8) -> Self {
        Self { render_layer, ..default() }
    }

    pub fn with_view_direction(mut self, direction: ViewDirection) -> Self {
        self.view_direction = direction;
        self
    }
}

impl Default for ParallaxCamera {
    fn default() -> Self {
        Self {
            render_layer: 0,
            limits: default(),
            view_direction: ViewDirection::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use crate::{ParallaxMoveEvent, ViewDirection};

    #[test]
    fn view_direction_scale_x() {
        assert_eq!(ViewDirection::Normal.scale_x(), 1.0);
        assert_eq!(ViewDirection::Mirrored.scale_x(), -1.0);
        assert_eq!(ViewDirection::default(), ViewDirection::Normal);
    }

    #[test]
    fn test_parallax_event() {
        let camera = Entity::from_raw_u32(0).unwrap();

        let no_movement = ParallaxMoveEvent {
            translation: Vec2::ZERO,
            rotation: 0.,
            camera,
        };
        assert!(!no_movement.has_translation());
        assert!(!no_movement.has_up_translation());
        assert!(!no_movement.has_down_translation());
        assert!(!no_movement.has_left_translation());
        assert!(!no_movement.has_right_translation());

        let up = ParallaxMoveEvent {
            translation: Vec2::new(0., 1.),
            rotation: 0.,
            camera,
        };
        assert!(up.has_translation());
        assert!(up.has_up_translation());
        assert!(!up.has_down_translation());
        assert!(!up.has_left_translation());
        assert!(!up.has_right_translation());

        let down = ParallaxMoveEvent {
            translation: Vec2::new(0., -1.),
            rotation: 0.,
            camera,
        };
        assert!(down.has_translation());
        assert!(!down.has_up_translation());
        assert!(down.has_down_translation());
        assert!(!down.has_left_translation());
        assert!(!down.has_right_translation());

        let left = ParallaxMoveEvent {
            translation: Vec2::new(-1., 0.),
            rotation: 0.,
            camera,
        };
        assert!(left.has_translation());
        assert!(!left.has_up_translation());
        assert!(!left.has_down_translation());
        assert!(left.has_left_translation());
        assert!(!left.has_right_translation());

        let right = ParallaxMoveEvent {
            translation: Vec2::new(1., 0.),
            rotation: 0.,
            camera,
        };
        assert!(right.has_translation());
        assert!(!right.has_up_translation());
        assert!(!right.has_down_translation());
        assert!(!right.has_left_translation());
        assert!(right.has_right_translation());

        let left_down = ParallaxMoveEvent {
            translation: Vec2::new(-1., -1.),
            rotation: 0.,
            camera,
        };
        assert!(left_down.has_translation());
        assert!(!left_down.has_up_translation());
        assert!(left_down.has_down_translation());
        assert!(left_down.has_left_translation());
        assert!(!left_down.has_right_translation());

        let up_right = ParallaxMoveEvent {
            translation: Vec2::new(1., 1.),
            rotation: 0.,
            camera,
        };
        assert!(up_right.has_translation());
        assert!(up_right.has_up_translation());
        assert!(!up_right.has_down_translation());
        assert!(!up_right.has_left_translation());
        assert!(up_right.has_right_translation());
    }
}
