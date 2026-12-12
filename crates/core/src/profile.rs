use crate::{
    GAME_PACKAGE,
    geometry::{Canvas, Point, Reference, in_unit},
};
use crate::{localized, msg};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Physical(pub u16);

pub const LEFT: Physical = Physical(272);
pub const TAB: Physical = Physical(15);
pub const F8: Physical = Physical(66);

// The P0 editor accepts discrete keyboard positions and five-button mice.
const KEYS: &[(u16, &str)] = &[
    (2, "KEY_1"),
    (3, "KEY_2"),
    (4, "KEY_3"),
    (5, "KEY_4"),
    (6, "KEY_5"),
    (7, "KEY_6"),
    (8, "KEY_7"),
    (9, "KEY_8"),
    (10, "KEY_9"),
    (11, "KEY_0"),
    (12, "KEY_MINUS"),
    (13, "KEY_EQUAL"),
    (14, "KEY_BACKSPACE"),
    (16, "KEY_Q"),
    (17, "KEY_W"),
    (18, "KEY_E"),
    (19, "KEY_R"),
    (20, "KEY_T"),
    (21, "KEY_Y"),
    (22, "KEY_U"),
    (23, "KEY_I"),
    (24, "KEY_O"),
    (25, "KEY_P"),
    (26, "KEY_LEFTBRACE"),
    (27, "KEY_RIGHTBRACE"),
    (28, "KEY_ENTER"),
    (30, "KEY_A"),
    (31, "KEY_S"),
    (32, "KEY_D"),
    (33, "KEY_F"),
    (34, "KEY_G"),
    (35, "KEY_H"),
    (36, "KEY_J"),
    (37, "KEY_K"),
    (38, "KEY_L"),
    (39, "KEY_SEMICOLON"),
    (40, "KEY_APOSTROPHE"),
    (41, "KEY_GRAVE"),
    (43, "KEY_BACKSLASH"),
    (44, "KEY_Z"),
    (45, "KEY_X"),
    (46, "KEY_C"),
    (47, "KEY_V"),
    (48, "KEY_B"),
    (49, "KEY_N"),
    (50, "KEY_M"),
    (51, "KEY_COMMA"),
    (52, "KEY_DOT"),
    (53, "KEY_SLASH"),
    (55, "KEY_KPASTERISK"),
    (57, "KEY_SPACE"),
    (59, "KEY_F1"),
    (60, "KEY_F2"),
    (61, "KEY_F3"),
    (62, "KEY_F4"),
    (63, "KEY_F5"),
    (64, "KEY_F6"),
    (65, "KEY_F7"),
    (67, "KEY_F9"),
    (68, "KEY_F10"),
    (71, "KEY_KP7"),
    (72, "KEY_KP8"),
    (73, "KEY_KP9"),
    (74, "KEY_KPMINUS"),
    (75, "KEY_KP4"),
    (76, "KEY_KP5"),
    (77, "KEY_KP6"),
    (78, "KEY_KPPLUS"),
    (79, "KEY_KP1"),
    (80, "KEY_KP2"),
    (81, "KEY_KP3"),
    (82, "KEY_KP0"),
    (83, "KEY_KPDOT"),
    (86, "KEY_102ND"),
    (87, "KEY_F11"),
    (88, "KEY_F12"),
    (96, "KEY_KPENTER"),
    (98, "KEY_KPSLASH"),
    (102, "KEY_HOME"),
    (103, "KEY_UP"),
    (104, "KEY_PAGEUP"),
    (105, "KEY_LEFT"),
    (106, "KEY_RIGHT"),
    (107, "KEY_END"),
    (108, "KEY_DOWN"),
    (109, "KEY_PAGEDOWN"),
    (110, "KEY_INSERT"),
    (111, "KEY_DELETE"),
];
const BUTTONS: &[(u16, &str)] = &[
    (273, "BTN_RIGHT"),
    (274, "BTN_MIDDLE"),
    (275, "BTN_SIDE"),
    (276, "BTN_EXTRA"),
    (277, "BTN_FORWARD"),
    (278, "BTN_BACK"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Key,
    Button,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub kind: Kind,
    pub code: String,
}

impl Binding {
    fn codes(kind: Kind) -> &'static [(u16, &'static str)] {
        match kind {
            Kind::Key => KEYS,
            Kind::Button => BUTTONS,
        }
    }

    pub fn physical(&self) -> Option<Physical> {
        Self::codes(self.kind)
            .iter()
            .find(|(_, name)| *name == self.code)
            .map(|(code, _)| Physical(*code))
    }

    pub fn from_physical(kind: Kind, physical: Physical) -> Option<Self> {
        let (_, code) = Self::codes(kind)
            .iter()
            .find(|(code, _)| *code == physical.0)?;
        Some(Self {
            kind,
            code: (*code).into(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Up,
    Left,
    Down,
    Right,
    Quick,
    Aim,
}

impl Action {
    pub const ALL: [Self; 6] = [
        Self::Up,
        Self::Left,
        Self::Down,
        Self::Right,
        Self::Quick,
        Self::Aim,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Up => msg::UP.get(),
            Self::Left => msg::LEFT.get(),
            Self::Down => msg::DOWN.get(),
            Self::Right => msg::RIGHT.get(),
            Self::Quick => msg::QUICK_ATTACK.get(),
            Self::Aim => msg::MANUAL_AIM.get(),
        }
    }

    pub fn accepts(self, binding: &Binding) -> bool {
        binding.physical().is_some()
            && (binding.kind == Kind::Key || matches!(self, Self::Quick | Self::Aim))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bindings {
    pub move_up: Binding,
    pub move_left: Binding,
    pub move_down: Binding,
    pub move_right: Binding,
    pub quick_attack: Binding,
    pub aim_attack: Binding,
}

impl Bindings {
    pub fn get(&self, action: Action) -> &Binding {
        match action {
            Action::Up => &self.move_up,
            Action::Left => &self.move_left,
            Action::Down => &self.move_down,
            Action::Right => &self.move_right,
            Action::Quick => &self.quick_attack,
            Action::Aim => &self.aim_attack,
        }
    }

    pub fn set(&mut self, action: Action, binding: Binding) -> Result<(), String> {
        if !action.accepts(&binding) {
            return Err(msg::RESERVED_ACTION.get().into());
        }
        for other in Action::ALL {
            if action != other && *self.get(other) == binding {
                return Err(localized!(
                    "Кнопка уже назначена: {}",
                    "This key is already assigned to {}",
                    other.title()
                ));
            }
        }
        match action {
            Action::Up => self.move_up = binding,
            Action::Left => self.move_left = binding,
            Action::Down => self.move_down = binding,
            Action::Right => self.move_right = binding,
            Action::Quick => self.quick_attack = binding,
            Action::Aim => self.aim_attack = binding,
        }
        Ok(())
    }

    pub fn action(&self, physical: Physical) -> Option<Action> {
        Action::ALL
            .into_iter()
            .find(|action| self.get(*action).physical() == Some(physical))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    pub movement_center: Point,
    pub quick_attack: Point,
    pub attack_center: Point,
    pub aim_origin: Point,
    pub movement_radius: f64,
    pub attack_radius: f64,
    pub aim_sensitivity: f64,
    pub reference: Option<Reference>,
}

impl Geometry {
    pub fn validate_canvas(&self, canvas: Canvas) -> bool {
        [
            (self.movement_center, self.movement_radius),
            (self.attack_center, self.attack_radius),
        ]
        .into_iter()
        .all(|(center, radius)| {
            let [x, y] = canvas.position(center);
            let r = radius * canvas.short();
            [[x + r, y], [x - r, y], [x, y + r], [x, y - r]]
                .into_iter()
                .all(|p| canvas.normalize(p).is_some())
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub schema_version: u32,
    pub package: String,
    pub bindings: Bindings,
    pub geometry: Geometry,
}

impl Default for Profile {
    fn default() -> Self {
        let key = |n| Binding::from_physical(Kind::Key, Physical(n)).unwrap();
        Self {
            schema_version: 1,
            package: GAME_PACKAGE.into(),
            bindings: Bindings {
                move_up: key(17),
                move_left: key(30),
                move_down: key(31),
                move_right: key(32),
                quick_attack: key(57),
                aim_attack: Binding::from_physical(Kind::Button, Physical(273)).unwrap(),
            },
            geometry: Geometry {
                movement_center: [0.0950, 0.8364],
                quick_attack: [0.8846, 0.7293],
                attack_center: [0.8942, 0.7302],
                aim_origin: [0.5, 0.5],
                movement_radius: 0.10,
                attack_radius: 0.07,
                aim_sensitivity: 1.,
                reference: None,
            },
        }
    }
}

impl Profile {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 || self.package != GAME_PACKAGE {
            return Err(msg::INVALID_LEGACY.get().into());
        }
        let mut bindings = self.bindings.clone();
        for action in Action::ALL {
            bindings.set(action, self.bindings.get(action).clone())?;
        }
        let g = &self.geometry;
        if ![
            g.movement_center,
            g.quick_attack,
            g.attack_center,
            g.aim_origin,
        ]
        .into_iter()
        .all(in_unit)
            || ![g.movement_radius, g.attack_radius]
                .into_iter()
                .all(|r| r > 0.0 && r <= 0.5)
            || !(0.25..=4.0).contains(&g.aim_sensitivity)
        {
            return Err(msg::BAD_POINTS.get().into());
        }
        let reference = g.reference.unwrap_or(Reference {
            display: [1920, 1080],
            crop: crate::geometry::FULL,
        });
        if !reference
            .canvas(reference.display)
            .is_some_and(|c| g.validate_canvas(c))
        {
            return Err(msg::STICK_BOUNDS.get().into());
        }
        Ok(())
    }
}
