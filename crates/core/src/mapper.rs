use std::collections::HashMap;

use crate::{
    geometry::{Canvas, Point},
    profile::{Action, F8, LEFT, Physical, Profile, TAB},
};

pub type Nanos = u64;

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Route {
    pub session: u64,
    pub object: u64,
    pub task: u64,
    pub display: u32,
    pub incarnation: u64,
    pub geometry: u64,
    pub transport: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub route: Route,
    pub canvas: Canvas,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    Movement,
    Attack,
    Additional(u8),
}

impl Role {
    pub fn pointer_id(self) -> u32 {
        // The native left button uses u32::MAX. DroidLoom maps all of these
        // host identities to compact Android pointer IDs on the same display.
        let index = match self {
            Self::Movement => 0,
            Self::Attack => 1,
            Self::Additional(index) => u32::from(index) + 2,
        };
        u32::MAX - 1 - index
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Contact {
    Down(Role, Point),
    Move(Role, Point),
    Recenter(Role, Point),
    Up(Role, Point),
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Output {
    pub route: Route,
    pub contact: Contact,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edge {
    Press,
    Repeat,
    Release,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Owner {
    Native,
    Mapped(Action),
    Blocked,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Attack {
    Idle,
    Waiting,
    Centered,
    Aim(Point),
    Quick(Point),
}

impl Attack {
    fn held(self) -> bool {
        matches!(self, Self::Waiting | Self::Centered | Self::Aim(_))
    }
}

pub struct Mapper {
    target: Option<Target>,
    held: HashMap<Physical, Owner>,
    movement: Option<Point>,
    attack: Attack,
    cursor: Option<Point>,
}

impl Default for Mapper {
    fn default() -> Self {
        Self {
            target: None,
            held: HashMap::new(),
            movement: None,
            attack: Attack::Idle,
            cursor: None,
        }
    }
}

impl Mapper {
    pub fn target(&self) -> Option<Target> {
        self.target
    }
    pub fn has_contacts(&self) -> bool {
        self.movement.is_some() || matches!(self.attack, Attack::Quick(..) | Attack::Aim(_))
    }

    pub fn reset(&mut self, out: &mut Vec<Output>) {
        if self.has_contacts() {
            self.emit(Contact::Cancel, out);
        }
        self.movement = None;
        self.attack = Attack::Idle;
        self.cursor = None;
        for owner in self.held.values_mut() {
            if matches!(owner, Owner::Mapped(_)) {
                *owner = Owner::Blocked;
            }
        }
    }

    pub fn set_target(&mut self, target: Option<Target>, out: &mut Vec<Output>) {
        if self.target != target {
            self.reset(out);
            self.target = target;
        }
    }

    pub fn keyboard_enter(&mut self, held: impl IntoIterator<Item = Physical>) {
        self.held.retain(|key, _| key.0 >= LEFT.0);
        self.held
            .extend(held.into_iter().map(|key| (key, Owner::Blocked)));
    }

    fn emit(&self, contact: Contact, out: &mut Vec<Output>) {
        if let Some(target) = self.target {
            out.push(Output {
                route: target.route,
                contact,
            });
        }
    }

    fn move_held(&self, action: Action) -> f64 {
        f64::from(u8::from(
            self.held
                .values()
                .any(|owner| *owner == Owner::Mapped(action)),
        ))
    }

    fn movement(&mut self, profile: &Profile, out: &mut Vec<Output>) {
        let Some(Target { canvas, .. }) = self.target else {
            return;
        };
        let dx = self.move_held(Action::Right) - self.move_held(Action::Left);
        let dy = self.move_held(Action::Down) - self.move_held(Action::Up);
        let len = dx.hypot(dy);
        if len == 0.0 {
            if let Some(point) = self.movement.take() {
                self.emit(Contact::Up(Role::Movement, point), out);
            }
            return;
        }
        let center = canvas.position(profile.geometry.movement_center);
        let r = canvas.short() * profile.geometry.movement_radius;
        let next = [center[0] + dx / len * r, center[1] + dy / len * r];
        if self.movement == Some(next) {
            return;
        }
        if self.movement.replace(next).is_none() {
            self.emit(Contact::Down(Role::Movement, center), out);
        }
        self.emit(Contact::Move(Role::Movement, next), out);
    }

    fn cancel_aim(&mut self, profile: &Profile, out: &mut Vec<Output>) {
        if matches!(self.attack, Attack::Aim(_)) {
            self.emit(Contact::Cancel, out);
            self.movement = None;
            self.movement(profile, out);
        }
        self.attack = Attack::Idle;
    }

    pub fn cursor(&mut self, point: Option<Point>, profile: &Profile, out: &mut Vec<Output>) {
        let Some(Target { canvas, .. }) = self.target else {
            return;
        };
        let previous = self.cursor;
        self.cursor = point.filter(|p| canvas.normalize(*p).is_some());
        if !self.attack.held() {
            return;
        }
        let Some(point) = self.cursor else {
            self.reset(out);
            return;
        };
        if crate::aim::cancel_edge(canvas, point) {
            if self.cursor != previous {
                self.cancel_aim(profile, out);
            }
            return;
        }
        let origin = canvas.position(profile.geometry.aim_origin);
        if self.attack == Attack::Centered && !crate::aim::can_resume(canvas, origin, point) {
            return;
        }
        let Some([dx, dy]) = crate::aim::displacement(
            canvas,
            origin,
            point,
            profile.geometry.attack_radius,
            profile.geometry.aim_sensitivity,
        ) else {
            if matches!(self.attack, Attack::Aim(_)) {
                self.cancel_aim(profile, out);
            }
            self.attack = Attack::Centered;
            return;
        };
        let center = canvas.position(profile.geometry.attack_center);
        let next = [center[0] + dx, center[1] + dy];
        if self.attack == Attack::Aim(next) {
            return;
        }
        if matches!(self.attack, Attack::Waiting | Attack::Centered) {
            self.emit(Contact::Down(Role::Attack, center), out);
        }
        self.emit(Contact::Move(Role::Attack, next), out);
        self.attack = Attack::Aim(next);
    }

    pub fn button(
        &mut self,
        key: Physical,
        edge: Edge,
        _now: Nanos,
        modified: bool,
        native_touch: bool,
        profile: &Profile,
        out: &mut Vec<Output>,
    ) -> bool {
        if edge == Edge::Release {
            let Some(owner) = self.held.remove(&key) else {
                return self.target.is_some();
            };
            if let Owner::Mapped(action) = owner {
                match action {
                    Action::Aim => {
                        if let Attack::Aim(point) = self.attack {
                            self.emit(Contact::Move(Role::Attack, point), out);
                            self.emit(Contact::Up(Role::Attack, point), out);
                        }
                        if self.attack.held() {
                            self.attack = Attack::Idle;
                        }
                    }
                    Action::Quick => {
                        if let Attack::Quick(point) = self.attack {
                            self.emit(Contact::Up(Role::Attack, point), out);
                            self.attack = Attack::Idle;
                        }
                    }
                    _ => self.movement(profile, out),
                }
            }
            return owner != Owner::Native;
        }
        if let Some(owner) = self.held.get(&key) {
            return *owner != Owner::Native;
        }
        if edge == Edge::Repeat {
            return self.target.is_some();
        }
        let mut owner = Owner::Native;
        if let Some(Target { canvas, .. }) = self.target
            && !modified
        {
            if key == TAB && self.attack.held() {
                owner = Owner::Blocked;
                self.cancel_aim(profile, out);
            } else if key == LEFT && self.has_contacts() {
                owner = Owner::Blocked;
            } else if let Some(action) = profile.bindings.action(key) {
                owner = if native_touch {
                    Owner::Blocked
                } else {
                    Owner::Mapped(action)
                };
                self.held.insert(key, owner);
                if !native_touch {
                    match action {
                        Action::Quick if self.attack == Attack::Idle => {
                            let point = canvas.position(profile.geometry.quick_attack);
                            self.emit(Contact::Down(Role::Attack, point), out);
                            self.attack = Attack::Quick(point);
                        }
                        Action::Aim if self.attack == Attack::Idle && self.cursor.is_some() => {
                            self.attack = Attack::Waiting;
                            self.cursor(self.cursor, profile, out);
                        }
                        Action::Quick | Action::Aim => {
                            // A release from a rejected press must not complete a later aim.
                            owner = Owner::Blocked;
                        }
                        _ => self.movement(profile, out),
                    }
                }
            }
        }
        self.held.insert(key, owner);
        owner != Owner::Native
    }

    pub fn toggle_press(&mut self, edge: Edge, eligible: bool, modified: bool) -> (bool, bool) {
        if edge == Edge::Release {
            return (self.held.remove(&F8) == Some(Owner::Blocked), false);
        }
        if let Some(owner) = self.held.get(&F8) {
            return (*owner == Owner::Blocked, false);
        }
        if eligible && !modified && edge == Edge::Press {
            self.held.insert(F8, Owner::Blocked);
            return (true, true);
        }
        if edge == Edge::Press {
            self.held.insert(F8, Owner::Native);
        }
        (false, false)
    }

    pub fn consume_click(&mut self) -> bool {
        if self.held.contains_key(&LEFT) {
            return false;
        }
        self.held.insert(LEFT, Owner::Blocked);
        true
    }
}
