use crate::{
    GAME_PACKAGE, control,
    geometry::{Canvas, FULL, Point, Reference, in_unit},
    profile::{Action, Binding, Kind, Physical, Profile as LegacyProfile},
};
use crate::{localized, msg};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::Path,
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

pub const STORE_LIMIT: usize = 4 * 1024 * 1024;
pub const CLIPBOARD_LIMIT: usize = 1024 * 1024;
pub const SCHEMA: u32 = 2;
pub const DEFAULT_HOLD_MS: u16 = 120;
// Previous Smart layouts put the gadget close to the lower edge. Keep
// this much room around the button, and clip longer drags along the ray.
const GADGET_CLEARANCE: f64 = 0.045;
pub const HOLD_MS: std::ops::RangeInclusive<u16> = 60..=450;
pub const DEFAULT_REFERENCE: Reference = Reference {
    display: [1920, 1080],
    crop: FULL,
};

fn new_id(prefix: &str) -> String {
    static NEXT: OnceLock<AtomicU64> = OnceLock::new();
    let next = NEXT.get_or_init(|| {
        AtomicU64::new(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64,
        )
    });
    format!("{prefix}-{:x}", next.fetch_add(1, Ordering::Relaxed))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Store {
    pub schema_version: u32,
    pub revision: u64,
    pub active_profile: String,
    pub profiles: Vec<Layout>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub id: String,
    pub name: String,
    pub package: String,
    pub reference: Option<Reference>,
    pub groups: Vec<Group>,
    pub elements: Vec<Element>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    /// Opt in to a fixed pulse for games that must ignore holds.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub single_tap: bool,
    #[serde(flatten)]
    pub shape: Shape,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Shape {
    MoveStick {
        center: Point,
        radius: f64,
        bindings: Directions,
    },
    Tap {
        point: Point,
        binding: Option<Binding>,
    },
    AimStick {
        center: Point,
        origin: Point,
        radius: f64,
        sensitivity: f64,
        binding: Option<Binding>,
    },
    TapAim {
        center: Point,
        origin: Point,
        radius: f64,
        sensitivity: f64,
        hold_ms: u16,
        binding: Option<Binding>,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Directions {
    pub up: Option<Binding>,
    pub left: Option<Binding>,
    pub down: Option<Binding>,
    pub right: Option<Binding>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElementKind {
    Move,
    Tap,
    Aim,
    TapAim,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 96
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

pub fn valid_name(name: &str) -> bool {
    name.trim() == name
        && !name.is_empty()
        && name.len() <= 192
        && !name.chars().any(char::is_control)
}

impl Shape {
    pub fn kind(&self) -> ElementKind {
        match self {
            Self::MoveStick { .. } => ElementKind::Move,
            Self::Tap { .. } => ElementKind::Tap,
            Self::AimStick { .. } => ElementKind::Aim,
            Self::TapAim { .. } => ElementKind::TapAim,
        }
    }

    pub fn slots(&self) -> &'static [Action] {
        match self {
            Self::MoveStick { .. } => &Action::ALL[..4],
            Self::Tap { .. } => &[Action::Quick],
            Self::AimStick { .. } | Self::TapAim { .. } => &[Action::Aim],
        }
    }

    pub fn binding(&self, slot: Action) -> Option<&Binding> {
        match (self, slot) {
            (Self::MoveStick { bindings, .. }, Action::Up) => bindings.up.as_ref(),
            (Self::MoveStick { bindings, .. }, Action::Left) => bindings.left.as_ref(),
            (Self::MoveStick { bindings, .. }, Action::Down) => bindings.down.as_ref(),
            (Self::MoveStick { bindings, .. }, Action::Right) => bindings.right.as_ref(),
            (Self::Tap { binding, .. }, Action::Quick)
            | (Self::AimStick { binding, .. } | Self::TapAim { binding, .. }, Action::Aim) => {
                binding.as_ref()
            }
            _ => None,
        }
    }

    fn set(&mut self, slot: Action, value: Option<Binding>) {
        match (self, slot) {
            (Self::MoveStick { bindings, .. }, Action::Up) => bindings.up = value,
            (Self::MoveStick { bindings, .. }, Action::Left) => bindings.left = value,
            (Self::MoveStick { bindings, .. }, Action::Down) => bindings.down = value,
            (Self::MoveStick { bindings, .. }, Action::Right) => bindings.right = value,
            (Self::Tap { binding, .. }, Action::Quick)
            | (Self::AimStick { binding, .. } | Self::TapAim { binding, .. }, Action::Aim) => {
                *binding = value
            }
            _ => unreachable!("slot must be checked before assignment"),
        }
    }

    pub fn ready(&self) -> bool {
        self.slots()
            .iter()
            .all(|slot| self.binding(*slot).is_some())
    }

    pub fn point(&self) -> Point {
        match self {
            Self::MoveStick { center, .. }
            | Self::AimStick { center, .. }
            | Self::TapAim { center, .. } => *center,
            Self::Tap { point, .. } => *point,
        }
    }

    pub fn point_mut(&mut self) -> &mut Point {
        match self {
            Self::MoveStick { center, .. }
            | Self::AimStick { center, .. }
            | Self::TapAim { center, .. } => center,
            Self::Tap { point, .. } => point,
        }
    }

    pub fn radius(&self) -> f64 {
        match self {
            Self::MoveStick { radius, .. }
            | Self::AimStick { radius, .. }
            | Self::TapAim { radius, .. } => *radius,
            Self::Tap { .. } => 0.0,
        }
    }

    pub fn aim_geometry(&self) -> Option<(Point, f64, f64)> {
        match self {
            Self::AimStick {
                origin,
                radius,
                sensitivity,
                ..
            }
            | Self::TapAim {
                origin,
                radius,
                sensitivity,
                ..
            } => Some((*origin, *radius, *sensitivity)),
            _ => None,
        }
    }

    pub fn aim_origin_mut(&mut self) -> Option<&mut Point> {
        match self {
            Self::AimStick { origin, .. } | Self::TapAim { origin, .. } => Some(origin),
            _ => None,
        }
    }

    pub fn slot_title(&self, slot: Action) -> &'static str {
        if self.kind() == ElementKind::TapAim {
            msg::TAP_AIM.get()
        } else {
            slot.title()
        }
    }

    fn padding(&self, canvas: Canvas, axis: usize) -> f64 {
        let radius = match self {
            Self::TapAim { radius, .. } => radius.min(GADGET_CLEARANCE),
            _ => self.radius(),
        };
        radius * canvas.short() / canvas.size[axis]
    }

    pub fn fits(&self, canvas: Canvas) -> bool {
        let p = self.point();
        let r = self.radius();
        in_unit(p)
            && (0.0..=0.5).contains(&r)
            && (r > 0.0 || self.kind() == ElementKind::Tap)
            && (0..2).all(|axis| {
                let padding = self.padding(canvas, axis);
                p[axis] >= padding && p[axis] + padding < 1.0
            })
            && self.aim_geometry().is_none_or(|(origin, _, sensitivity)| {
                in_unit(origin) && (0.25..=4.0).contains(&sensitivity)
            })
            && !matches!(self, Self::TapAim { hold_ms, .. } if !HOLD_MS.contains(hold_ms))
    }
}

fn stock_label<'a>(name: &'a str, defaults: &[crate::i18n::Text]) -> &'a str {
    defaults
        .iter()
        .find(|t| t.ru == name || t.en == name)
        .map_or(name, |t| t.get())
}

impl Element {
    pub fn label(&self) -> &str {
        stock_label(
            &self.name,
            &[
                msg::MOVEMENT,
                msg::APP_TAP,
                msg::TAP,
                msg::TAP_AIM,
                msg::QUICK_ATTACK,
                msg::MANUAL_AIM,
                msg::SUPER_AIM,
                msg::QUICK_SUPER,
                msg::GADGET,
                msg::HYPERCHARGE,
            ],
        )
    }

    pub fn new(name: &str, shape: Shape) -> Self {
        Self {
            id: new_id("element"),
            name: name.into(),
            enabled: false,
            group_id: None,
            single_tap: false,
            shape,
        }
    }

    pub fn template(kind: ElementKind, point: Point) -> Self {
        match kind {
            ElementKind::Move => Self::new(
                msg::MOVEMENT.ru,
                Shape::MoveStick {
                    center: point,
                    radius: 0.10,
                    bindings: Directions::default(),
                },
            ),
            ElementKind::Tap => Self::new(
                msg::TAP.ru,
                Shape::Tap {
                    point,
                    binding: None,
                },
            ),
            ElementKind::Aim => Self::new(
                msg::MANUAL_AIM.ru,
                Shape::AimStick {
                    center: point,
                    origin: crate::aim::DEFAULT_ORIGIN,
                    radius: 0.07,
                    sensitivity: 1.0,
                    binding: None,
                },
            ),
            ElementKind::TapAim => Self::new(
                msg::TAP_AIM.ru,
                Shape::TapAim {
                    center: point,
                    origin: crate::aim::DEFAULT_ORIGIN,
                    radius: 0.07,
                    sensitivity: 1.0,
                    hold_ms: DEFAULT_HOLD_MS,
                    binding: None,
                },
            ),
        }
    }
}

impl Group {
    pub fn label(&self) -> &str {
        stock_label(&self.name, &[msg::MAIN_ATTACK, msg::SUPER, msg::TAP_AIM])
    }

    pub fn new(name: &str) -> Self {
        Self {
            id: new_id("group"),
            name: name.into(),
        }
    }
}

impl Layout {
    pub fn empty(name: &str, reference: Option<Reference>) -> Self {
        Self {
            id: new_id("profile"),
            name: name.into(),
            package: GAME_PACKAGE.into(),
            reference,
            groups: Vec::new(),
            elements: Vec::new(),
        }
    }

    pub fn label(&self) -> &str {
        if self.package != GAME_PACKAGE && self.id == "profile-default" {
            stock_label(&self.name, &[msg::APP_LAYOUT])
        } else {
            &self.name
        }
    }

    pub fn canvas(&self, display: [u32; 2]) -> Option<Canvas> {
        let canvas = if self.package == GAME_PACKAGE {
            self.reference?.canvas(display)?
        } else {
            self.reference
                .unwrap_or(DEFAULT_REFERENCE)
                .app_canvas(display)?
        };
        self.elements
            .iter()
            .all(|element| element.shape.fits(canvas))
            .then_some(canvas)
    }

    pub fn design_canvas(&self) -> Option<Canvas> {
        let reference = self.reference.unwrap_or(DEFAULT_REFERENCE);
        if self.package == GAME_PACKAGE {
            reference.canvas(reference.display)
        } else {
            reference.app_canvas(reference.display)
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if !crate::apps::valid_package(&self.package)
            || !valid_id(&self.id)
            || !valid_name(&self.name)
        {
            return Err(msg::INVALID_PROFILE.get().into());
        }
        let canvas = self.design_canvas().ok_or(msg::INVALID_CANVAS.get())?;
        let mut group_ids = HashSet::new();
        for group in &self.groups {
            if !valid_id(&group.id) || !valid_name(&group.name) || !group_ids.insert(&group.id) {
                return Err(msg::INVALID_GROUP.get().into());
            }
        }
        let mut ids = HashSet::new();
        let mut physical = HashSet::new();
        for element in &self.elements {
            if (element.single_tap && element.shape.kind() != ElementKind::Tap)
                || !valid_id(&element.id)
                || !valid_name(&element.name)
                || !ids.insert(&element.id)
            {
                return Err(msg::INVALID_ELEMENT.get().into());
            }
            if element
                .group_id
                .as_ref()
                .is_some_and(|group| !group_ids.contains(group))
            {
                return Err(msg::MISSING_GROUP.get().into());
            }
            if !element.shape.fits(canvas) {
                return Err(localized!(
                    "Проверьте геометрию элемента «{}»",
                    "Check the position and size of “{}”",
                    element.label()
                ));
            }
            if element.enabled && !element.shape.ready() {
                return Err(localized!(
                    "Заполните все привязки элемента «{}»",
                    "Assign all bindings for “{}”",
                    element.label()
                ));
            }
            for slot in element.shape.slots() {
                if let Some(binding) = element.shape.binding(*slot) {
                    if !slot.accepts(binding) {
                        return Err(msg::BAD_KEY.get().into());
                    }
                    if !physical.insert(binding.physical().unwrap()) {
                        return Err(msg::DUPLICATE_KEY.get().into());
                    }
                }
            }
        }
        Ok(())
    }

    pub fn assign(
        &mut self,
        id: &str,
        slot: Action,
        binding: Option<Binding>,
        transfer: bool,
    ) -> Result<(), String> {
        let target = self
            .elements
            .iter()
            .position(|element| element.id == id)
            .ok_or(msg::REMOVED.get())?;
        if !self.elements[target].shape.slots().contains(&slot)
            || binding.as_ref().is_some_and(|b| !slot.accepts(b))
        {
            return Err(msg::BAD_BINDING.get().into());
        }
        let physical = binding.as_ref().and_then(Binding::physical);
        if let Some(physical) = physical {
            for (i, element) in self.elements.iter_mut().enumerate() {
                for other in element.shape.slots() {
                    if (i, *other) == (target, slot)
                        || element.shape.binding(*other).and_then(Binding::physical)
                            != Some(physical)
                    {
                        continue;
                    }
                    if !transfer {
                        return Err(localized!(
                            "Кнопка занята в элементе «{}»",
                            "This key is assigned to “{}”",
                            element.label()
                        ));
                    }
                    element.shape.set(*other, None);
                    element.enabled = false;
                }
            }
        }
        let element = &mut self.elements[target];
        element.shape.set(slot, binding);
        element.enabled &= element.shape.ready();
        Ok(())
    }

    pub fn reidentify(&mut self) {
        self.id = new_id("profile");
        let mut groups = HashMap::new();
        for group in &mut self.groups {
            groups.insert(group.id.clone(), new_id("group"));
            group.id.clone_from(&groups[&group.id]);
        }
        for element in &mut self.elements {
            element.id = new_id("element");
            element.group_id = element.group_id.as_ref().map(|id| groups[id].clone());
        }
    }

    pub fn move_elements(&mut self, ids: &HashSet<String>, delta: Point) -> Result<(), String> {
        let canvas = self.design_canvas().ok_or(msg::NO_CANVAS.get())?;
        translate(
            self.elements
                .iter_mut()
                .filter(|e| ids.contains(&e.id))
                .collect(),
            delta,
            canvas,
        )
    }

    pub fn application(package: &str, reference: Option<Reference>) -> Self {
        let mut base = LegacyProfile::default();
        base.geometry.movement_center = [0.18, 0.79];
        base.geometry.quick_attack = [0.82, 0.79];
        base.geometry.attack_center = base.geometry.quick_attack;
        base.geometry.attack_radius = 0.10;
        let mut layout = Layout::from_legacy(&base);
        layout.package = package.into();
        layout.reference = reference;
        layout.name = msg::APP_LAYOUT.get().into();
        layout.elements[1].name = msg::APP_TAP.ru.into();
        layout.groups[0].name = msg::TAP_AIM.ru.into();
        layout
    }

    pub fn smart(reference: Option<Reference>) -> Self {
        let mut preset = LegacyProfile::default();
        preset.geometry.aim_origin = crate::aim::DEFAULT_ORIGIN;
        // These are measurements on two native Android surfaces, not a
        // uniform scaling of the stick positions from a single screenshot.
        let qhd = reference.is_some_and(|r| r.display == [2560, 1440] && r.crop == FULL);
        let full_hd = reference.is_some_and(|r| r == DEFAULT_REFERENCE);
        let [movement, attack, super_center, gadget_center, hypercharge] = if qhd {
            [
                [116., 1326.],
                [2390., 1240.],
                [2296., 1290.],
                [2380., 1370.],
                [2224., 1380.],
            ]
            .map(|[x, y]| [x / 2560., y / 1440.])
        } else {
            [
                [112., 969.],
                [1797., 903.],
                [1664., 956.],
                [1748., 1022.],
                [1597., 1025.],
            ]
            .map(|[x, y]| [x / 1920., y / 1080.])
        };
        preset.geometry.movement_center = movement;
        preset.geometry.movement_radius = 0.06;
        preset.geometry.quick_attack = attack;
        preset.geometry.attack_center = attack;
        if qhd || full_hd {
            preset.geometry.attack_radius = 0.1;
        }
        let mut layout = Layout::from_legacy(&preset);
        layout.reference = reference;
        let super_group = Group::new(msg::SUPER.ru);
        let key = |code| Binding::from_physical(Kind::Key, Physical(code));
        let mut super_aim = Element::new(
            msg::SUPER_AIM.ru,
            Shape::AimStick {
                center: super_center,
                origin: crate::aim::DEFAULT_ORIGIN,
                radius: preset.geometry.attack_radius,
                sensitivity: 1.0,
                binding: key(18),
            },
        );
        let mut super_tap = Element::new(
            msg::QUICK_SUPER.ru,
            Shape::Tap {
                point: super_center,
                binding: key(16),
            },
        );
        super_aim.group_id = Some(super_group.id.clone());
        super_tap.group_id = Some(super_group.id.clone());
        let gadget = Element::new(
            msg::GADGET.ru,
            Shape::TapAim {
                center: gadget_center,
                origin: crate::aim::DEFAULT_ORIGIN,
                radius: preset.geometry.attack_radius,
                sensitivity: 1.0,
                hold_ms: DEFAULT_HOLD_MS,
                binding: key(33),
            },
        );
        let hypercharge = Element::new(
            msg::HYPERCHARGE.ru,
            Shape::Tap {
                point: hypercharge,
                binding: key(19),
            },
        );
        layout.groups.push(super_group);
        layout
            .elements
            .extend([super_aim, super_tap, gadget, hypercharge]);
        for element in &mut layout.elements {
            element.enabled = true;
        }
        if layout.design_canvas().is_none_or(|canvas| {
            layout
                .elements
                .iter()
                .any(|element| !element.shape.fits(canvas))
        }) {
            layout.reference = None;
        }
        layout
    }

    pub fn add_smart(&mut self) -> Result<Vec<String>, String> {
        let smart = if self.package == GAME_PACKAGE {
            Self::smart(self.reference)
        } else {
            Self::application(&self.package, self.reference)
        };
        let matches = |expected: &Element, actual: &Element| {
            let same_shape = expected.shape.kind() == actual.shape.kind()
                || matches!(
                    (expected.shape.kind(), actual.shape.kind()),
                    (ElementKind::TapAim, ElementKind::Tap | ElementKind::Aim)
                        | (ElementKind::Tap, ElementKind::TapAim)
                );
            same_shape
                && (expected.name == actual.name
                    || (expected.shape.slots() == actual.shape.slots()
                        && expected.shape.slots().iter().all(|slot| {
                            expected.shape.binding(*slot) == actual.shape.binding(*slot)
                        }))
                    || (expected.shape.kind() == ElementKind::Move
                        && actual.enabled
                        && actual.shape.ready()))
        };
        let existing: Vec<_> = smart
            .elements
            .iter()
            .map(|expected| {
                self.elements
                    .iter()
                    .find(|actual| matches(expected, actual))
            })
            .collect();

        // Existing custom controls keep their bindings and grouping. A
        // missing partner joins its existing group when one is configured.
        let mut group_map = HashMap::new();
        let mut new_groups = Vec::new();
        for group in smart.groups {
            let mut members = smart
                .elements
                .iter()
                .zip(&existing)
                .filter(|(element, _)| element.group_id.as_ref() == Some(&group.id));
            let (mut matched, mut missing, mut actual_group) = (false, false, None);
            for (_, existing) in &mut members {
                if let Some(element) = existing {
                    if !matched {
                        actual_group = element.group_id.clone();
                    }
                    matched = true;
                } else {
                    missing = true;
                }
            }
            if missing && !matched {
                actual_group = Some(group.id.clone());
                new_groups.push(group.clone());
            }
            group_map.insert(group.id, actual_group);
        }

        let mut used = self.physical_codes();
        let mut added = Vec::new();
        for (mut element, existing) in smart.elements.into_iter().zip(existing) {
            if existing.is_some() {
                continue;
            }
            element.group_id = element
                .group_id
                .as_ref()
                .and_then(|id| group_map.get(id))
                .cloned()
                .flatten();
            for slot in element.shape.slots() {
                if element
                    .shape
                    .binding(*slot)
                    .and_then(Binding::physical)
                    .is_some_and(|code| !used.insert(code))
                {
                    element.shape.set(*slot, None);
                }
            }
            element.enabled = element.shape.ready();
            added.push(element);
        }

        let ids = added.iter().map(|e| e.id.clone()).collect::<Vec<_>>();
        let mut candidate = self.clone();
        candidate.groups.extend(new_groups);
        candidate.elements.extend(added);
        candidate.validate()?;
        *self = candidate;
        Ok(ids)
    }

    fn physical_codes(&self) -> HashSet<Physical> {
        self.elements
            .iter()
            .flat_map(|e| {
                e.shape
                    .slots()
                    .iter()
                    .filter_map(|s| e.shape.binding(*s)?.physical())
            })
            .collect()
    }
}

impl Layout {
    fn from_legacy(legacy: &LegacyProfile) -> Self {
        let g = &legacy.geometry;
        let b = &legacy.bindings;
        let mut layout = Layout::empty("Smart", g.reference);
        let group = Group::new(msg::MAIN_ATTACK.ru);
        layout.elements = vec![
            Element::new(
                msg::MOVEMENT.ru,
                Shape::MoveStick {
                    center: g.movement_center,
                    radius: g.movement_radius,
                    bindings: Directions {
                        up: Some(b.move_up.clone()),
                        left: Some(b.move_left.clone()),
                        down: Some(b.move_down.clone()),
                        right: Some(b.move_right.clone()),
                    },
                },
            ),
            Element::new(
                msg::QUICK_ATTACK.ru,
                Shape::Tap {
                    point: g.quick_attack,
                    binding: Some(b.quick_attack.clone()),
                },
            ),
            Element::new(
                msg::MANUAL_AIM.ru,
                Shape::AimStick {
                    center: g.attack_center,
                    origin: g.aim_origin,
                    radius: g.attack_radius,
                    sensitivity: g.aim_sensitivity,
                    binding: Some(b.aim_attack.clone()),
                },
            ),
        ];
        for (index, element) in layout.elements.iter_mut().enumerate() {
            element.enabled = true;
            if index != 0 {
                element.group_id = Some(group.id.clone());
            }
        }
        layout.groups.push(group);
        layout
    }
}

/// Reserved IDs let the two factory layouts coexist with user-named profiles.
/// Only these IDs are managed. A matching name alone never replaces user data.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    Qhd,
    FullHd,
}

impl Preset {
    pub const ALL: [Self; 2] = [Self::Qhd, Self::FullHd];

    pub fn id(self) -> &'static str {
        match self {
            Self::Qhd => "profile-starr-qhd",
            Self::FullHd => "profile-starr-fullhd",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Qhd => "Smart 2K",
            Self::FullHd => "Smart FullHD",
        }
    }

    pub fn for_display(display: [u32; 2]) -> Option<Self> {
        match display {
            [2560, 1440] => Some(Self::Qhd),
            [1920, 1080] => Some(Self::FullHd),
            _ => None,
        }
    }

    pub fn layout(self) -> Layout {
        let display = match self {
            Self::Qhd => [2560, 1440],
            Self::FullHd => [1920, 1080],
        };
        let mut layout = Layout::smart(Some(Reference {
            display,
            crop: FULL,
        }));
        layout.id = self.id().into();
        layout.name = self.name().into();
        self.stabilize_ids(&mut layout);
        layout
    }

    fn stabilize_ids(self, layout: &mut Layout) {
        let mut ids = HashMap::new();
        for (i, group) in layout.groups.iter_mut().enumerate() {
            let id = format!("{}-group-{i}", self.id());
            ids.insert(group.id.clone(), id.clone());
            group.id = id;
        }
        for (i, element) in layout.elements.iter_mut().enumerate() {
            element.id = format!("{}-element-{i}", self.id());
            if let Some(id) = &mut element.group_id
                && let Some(new_id) = ids.get(id)
            {
                id.clone_from(new_id);
            }
        }
    }
}

impl Store {
    pub fn smart() -> Self {
        let mut store = Self::with_layout(Preset::FullHd.layout());
        store.ensure_presets();
        store
    }

    pub fn from_legacy(legacy: &LegacyProfile) -> Result<Self, String> {
        legacy.validate()?;
        let mut store = Self::with_layout(Layout::from_legacy(legacy));
        store.ensure_presets();
        Ok(store)
    }

    pub fn application(package: &str) -> Self {
        let mut layout = Layout::application(package, None);
        layout.id = "profile-default".to_string();
        layout.name = msg::APP_LAYOUT.ru.to_owned();
        Self::with_layout(layout)
    }

    /// Keep a changed preset as a personal copy and restore the factory entry.
    /// Older Smart 2K layouts can have arbitrary group and element IDs.
    pub fn ensure_presets(&mut self) {
        if self
            .profiles
            .first()
            .is_some_and(|p| p.package != GAME_PACKAGE)
        {
            return;
        }
        for preset in Preset::ALL {
            let factory = preset.layout();
            if let Some(index) = self.profiles.iter().position(|p| p.id == preset.id()) {
                let mut normalized = self.profiles[index].clone();
                preset.stabilize_ids(&mut normalized);
                if normalized == factory {
                    continue;
                }
                // Upgrade only an otherwise unchanged pre-0.5.2 layout.
                // Keep its existing group, element and active profile IDs.
                let mut previous = factory.clone();
                if let Some(i) = previous
                    .elements
                    .iter()
                    .position(|e| e.shape.kind() == ElementKind::TapAim)
                    && let Shape::TapAim { radius, .. } = &mut previous.elements[i].shape
                {
                    *radius = GADGET_CLEARANCE;
                    if normalized == previous {
                        self.profiles[index].elements[i].shape = factory.elements[i].shape.clone();
                        continue;
                    }
                }
                let copy_name = self.available_name(preset.name());
                let custom = &mut self.profiles[index];
                custom.id = new_id("profile");
                if custom.name == preset.name() {
                    custom.name = copy_name;
                }
                if self.active_profile == preset.id() {
                    self.active_profile.clone_from(&custom.id);
                }
            }
            self.profiles.push(factory);
        }
    }

    fn with_layout(layout: Layout) -> Self {
        Self {
            schema_version: SCHEMA,
            revision: 0,
            active_profile: layout.id.clone(),
            profiles: vec![layout],
        }
    }

    pub fn active(&self) -> &Layout {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile)
            .expect("validated active profile")
    }

    pub fn active_mut(&mut self) -> &mut Layout {
        self.profiles
            .iter_mut()
            .find(|p| p.id == self.active_profile)
            .expect("validated active profile")
    }

    pub fn available_name(&self, base: &str) -> String {
        let names: HashSet<_> = self.profiles.iter().map(Layout::label).collect();
        if !names.contains(base) {
            return base.to_owned();
        }
        (2..)
            .map(|number| format!("{base} {number}"))
            .find(|name| !names.contains(name.as_str()))
            .expect("finite collection of layout names")
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != SCHEMA {
            return Err(msg::STORE_VERSION.get().into());
        }
        let mut ids = HashSet::new();
        for layout in &self.profiles {
            layout.validate()?;
            if self.profiles[0].package != layout.package {
                return Err(msg::WRONG_APP.get().into());
            }
            if !ids.insert(&layout.id) {
                return Err(msg::DUPLICATE_ID.get().into());
            }
        }
        if !ids.contains(&self.active_profile) {
            return Err(msg::NO_ACTIVE_PROFILE.get().into());
        }
        Ok(())
    }

    pub fn encoded(&self) -> Result<Vec<u8>, String> {
        self.validate()?;
        encoded(self, STORE_LIMIT)
    }
}

pub fn export(layout: &Layout) -> Result<Vec<u8>, String> {
    #[derive(Serialize)]
    struct Export<'a> {
        schema_version: u32,
        profile: &'a Layout,
    }
    encoded(
        &Export {
            schema_version: SCHEMA,
            profile: layout,
        },
        STORE_LIMIT,
    )
}

pub fn import(bytes: &[u8]) -> Result<Layout, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Import {
        schema_version: u32,
        profile: Layout,
    }
    if bytes.len() > STORE_LIMIT {
        return Err(msg::LAYOUT_LIMIT.get().into());
    }
    let mut import: Import =
        serde_json::from_slice(bytes).map_err(|e| format!("{} · {e}", msg::PARSE_LAYOUT.get()))?;
    if import.schema_version != SCHEMA {
        return Err(msg::LAYOUT_VERSION.get().into());
    }
    import.profile.validate()?;
    import.profile.reidentify();
    Ok(import.profile)
}

pub fn encoded(value: &impl Serialize, limit: usize) -> Result<Vec<u8>, String> {
    let mut buffer = Budget {
        data: Vec::new(),
        limit,
    };
    serde_json::to_writer(&mut buffer, value).map_err(|e| e.to_string())?;
    Ok(buffer.data)
}

struct Budget {
    data: Vec<u8>,
    limit: usize,
}

impl Write for Budget {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() > self.limit - self.data.len() {
            return Err(std::io::Error::other(msg::DATA_LIMIT.get()));
        }
        self.data.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub fn path() -> std::io::Result<std::path::PathBuf> {
    Ok(control::profile_path()?.with_file_name("profiles-v2.json"))
}

pub fn load_for(path: &Path, package: &str) -> Result<Option<Store>, String> {
    let store = load(path)?;
    if store
        .as_ref()
        .is_some_and(|s| s.active().package != package)
    {
        return Err(msg::WRONG_APP.get().into());
    }
    Ok(store)
}

pub fn load(path: &Path) -> Result<Option<Store>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut data = Vec::new();
    file.take((STORE_LIMIT + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() > STORE_LIMIT {
        return Err(msg::STORE_LIMIT.get().into());
    }
    let mut store: Store =
        serde_json::from_slice(&data).map_err(|e| format!("{} · {e}", msg::PARSE_STORE.get()))?;
    store.validate()?;
    store.ensure_presets();
    Ok(Some(store))
}

pub fn save(path: &Path, store: &Store, base: Option<u64>) -> Result<(), String> {
    let bytes = store.encoded()?;
    let actual = load(path)?.map(|s| s.revision);
    if actual != base {
        return Err(msg::STALE_STORE.get().into());
    }
    write_atomic(path, &bytes)
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path.parent().ok_or(msg::NO_STORE_DIR.get())?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    temp.write_all(bytes)
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    temp.persist(path).map_err(|e| e.error.to_string())?;
    File::open(parent)
        .and_then(|dir| dir.sync_all())
        .map_err(|e| e.to_string())
}

#[derive(Clone, Debug, Serialize)]
pub struct Clipboard {
    elements: Vec<Element>,
    groups: Vec<Group>,
}

pub struct Pasted {
    pub ids: Vec<String>,
    pub missing: Vec<String>,
}

impl Clipboard {
    pub fn copy(layout: &Layout, ids: &HashSet<String>) -> Result<Self, String> {
        let mut elements: Vec<_> = layout
            .elements
            .iter()
            .filter(|e| ids.contains(&e.id))
            .cloned()
            .collect();
        if elements.is_empty() {
            return Err(msg::COPY_SELECTION.get().into());
        }
        let mut counts = HashMap::new();
        for element in &elements {
            if let Some(id) = &element.group_id {
                *counts.entry(id.clone()).or_insert(0) += 1;
            }
        }
        let groups: Vec<_> = layout
            .groups
            .iter()
            .filter(|g| counts.get(&g.id).copied().unwrap_or_default() > 1)
            .cloned()
            .collect();
        for element in &mut elements {
            element.group_id = element.group_id.take().filter(|id| counts[id] > 1);
        }
        let result = Self { elements, groups };
        encoded(&result, CLIPBOARD_LIMIT)?;
        Ok(result)
    }

    pub fn paste(&self, layout: &mut Layout, anchor: Option<Point>) -> Result<Pasted, String> {
        let canvas = layout.design_canvas().ok_or(msg::NO_CANVAS.get())?;
        let mut groups = self.groups.clone();
        let mut ids = HashMap::new();
        for group in &mut groups {
            let new = new_id("group");
            ids.insert(std::mem::replace(&mut group.id, new.clone()), new);
        }
        let mut elements = self.elements.clone();
        let [x, y] = elements[0].shape.point();
        let delta = anchor.map_or([0.025, 0.025], |p| [p[0] - x, p[1] - y]);
        translate(elements.iter_mut().collect(), delta, canvas)?;
        let mut used = layout.physical_codes();
        let mut result = Pasted {
            ids: Vec::new(),
            missing: Vec::new(),
        };
        for element in &mut elements {
            element.id = new_id("element");
            element.group_id = element.group_id.as_ref().map(|id| ids[id].clone());
            for slot in element.shape.slots() {
                let free = element
                    .shape
                    .binding(*slot)
                    .filter(|binding| slot.accepts(binding))
                    .and_then(Binding::physical)
                    .is_some_and(|code| used.insert(code));
                if !free {
                    element.shape.set(*slot, None);
                    result.missing.push(format!(
                        "{} / {}",
                        element.label(),
                        element.shape.slot_title(*slot)
                    ));
                }
            }
            element.enabled &= element.shape.ready();
            result.ids.push(element.id.clone());
        }
        layout.elements.extend(elements);
        layout.groups.extend(groups);
        Ok(result)
    }
}

fn translate(
    mut elements: Vec<&mut Element>,
    mut delta: Point,
    canvas: Canvas,
) -> Result<(), String> {
    for (axis, component) in delta.iter_mut().enumerate() {
        let mut min: f64 = -1.0;
        let mut max: f64 = 1.0;
        for element in &elements {
            let point = element.shape.point()[axis];
            let padding = element.shape.padding(canvas, axis);
            min = min.max(padding - point);
            max = max.min(1.0 - 1e-12 - padding - point);
        }
        if min > max || !component.is_finite() {
            return Err(msg::PASTE_BOUNDS.get().into());
        }
        *component = component.clamp(min, max);
    }
    for element in &mut elements {
        let p = element.shape.point_mut();
        for axis in 0..2 {
            p[axis] += delta[axis];
        }
    }
    Ok(())
}
