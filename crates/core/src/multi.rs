use std::collections::HashMap;

use crate::{
    geometry::Point,
    mapper::{Contact, Edge, Nanos, Output, Role, Target},
    profile::{Action, F8, LEFT, Physical, TAB},
    profiles::{Element, ElementKind, Layout, Shape},
};

const PULSE: Nanos = 35_000_000;
// Android MotionEvent accepts up to 16 simultaneous pointers. The range
// of valid pointer IDs is larger than the number of concurrent contacts.
pub const MAX_CONTACTS: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Native,
    Blocked,
    Mapped(usize, Action),
}

#[derive(Clone, Copy)]
struct Touch {
    slot: Role,
    point: Point,
}

#[derive(Clone, Copy)]
enum Gesture {
    Moving(Touch),
    // A held tap has no timer until release. A pulse has a pending UP.
    Held(Touch, Nanos),
    Pulse(Touch, Nanos),
    // A centred hold keeps the ring it entered, even if an effect hides
    // the player. A fresh press or a return from outside has no anchor.
    Waiting(Option<Point>),
    TapOrAim(Nanos),
    // Keep the last projected origin for this contact only. A complete
    // visual occlusion must not move an in-flight throw to the fallback.
    Aiming(Touch, Point),
}

impl Gesture {
    fn touch(self) -> Option<Touch> {
        match self {
            Self::Moving(touch)
            | Self::Held(touch, _)
            | Self::Pulse(touch, _)
            | Self::Aiming(touch, _) => Some(touch),
            Self::Waiting(_) | Self::TapOrAim(_) => None,
        }
    }

    fn aiming(self) -> bool {
        matches!(
            self,
            Self::Waiting(_) | Self::TapOrAim(_) | Self::Aiming(..)
        )
    }
}

#[derive(Clone, Copy)]
enum AimEnd {
    Cancel,
    Suspend(Option<Point>),
}

#[derive(Default)]
pub struct MultiMapper {
    target: Option<Target>,
    linear_aim: bool,
    calibrated_fhd: bool,
    elements: Vec<Element>,
    index: HashMap<Physical, (usize, Action)>,
    held: HashMap<Physical, Owner>,
    // Ordered by the arriving Wayland edges, including aims waiting at neutral.
    active: Vec<(usize, Gesture)>,
    cursor: Option<Point>,
    player: Option<Point>,
    mouse_reserved: bool,
    rejected: u64,
    group_conflicts: u64,
    native_conflicts: u64,
}

impl MultiMapper {
    pub fn install(&mut self, layout: &Layout, out: &mut Vec<Output>) {
        self.set_target(None, out);
        self.linear_aim = layout.package != crate::GAME_PACKAGE;
        self.calibrated_fhd =
            !self.linear_aim && std::env::var("STARR_FHD_PROFILE").is_ok_and(|id| id == layout.id);
        self.elements = layout
            .elements
            .iter()
            .filter(|e| e.enabled)
            .cloned()
            .collect();
        self.index.clear();
        for (i, element) in self.elements.iter().enumerate() {
            for slot in element.shape.slots() {
                if let Some(key) = element.shape.binding(*slot).and_then(|b| b.physical()) {
                    self.index.insert(key, (i, *slot));
                }
            }
        }
    }

    pub fn target(&self) -> Option<Target> {
        self.target
    }
    pub fn rejected(&self) -> u64 {
        self.rejected
    }

    pub fn group_conflicts(&self) -> u64 {
        self.group_conflicts
    }
    pub fn native_conflicts(&self) -> u64 {
        self.native_conflicts
    }
    pub fn mouse_active(&self) -> bool {
        self.mouse_reserved
    }

    pub fn contacts(&self) -> usize {
        self.active
            .iter()
            .filter(|(_, g)| g.touch().is_some())
            .count()
    }

    pub fn has_contacts(&self) -> bool {
        self.active.iter().any(|(_, g)| g.touch().is_some())
    }

    pub fn set_target(&mut self, target: Option<Target>, out: &mut Vec<Output>) {
        if self.target != target {
            self.reset(out);
            self.player = None;
            self.target = target;
        }
    }

    pub fn reset(&mut self, out: &mut Vec<Output>) {
        if self.has_contacts() || self.mouse_reserved {
            self.emit(Contact::Cancel, out);
        }
        self.mouse_reserved = false;
        self.active.clear();
        self.cursor = None;
        for owner in self.held.values_mut() {
            if matches!(owner, Owner::Mapped(..)) {
                *owner = Owner::Blocked;
            }
        }
    }

    pub fn keyboard_enter(&mut self, held: impl IntoIterator<Item = Physical>) {
        self.held.retain(|key, _| key.0 >= LEFT.0);
        self.held
            .extend(held.into_iter().map(|key| (key, Owner::Blocked)));
    }

    // The local editor claims only fresh presses. Existing owners keep the tail.
    pub fn claim(&mut self, key: Physical, edge: Edge) -> bool {
        if edge == Edge::Press && !self.held.contains_key(&key) {
            self.held.insert(key, Owner::Blocked);
            return true;
        }
        false
    }

    pub fn seen(&self, key: Physical) -> bool {
        self.held.contains_key(&key)
    }

    pub fn toggle_press(&mut self, edge: Edge, eligible: bool, modified: bool) -> (bool, bool) {
        if edge == Edge::Release {
            return (self.held.remove(&F8) == Some(Owner::Blocked), false);
        }
        if let Some(owner) = self.held.get(&F8) {
            return (*owner == Owner::Blocked, false);
        }
        if eligible && !modified && self.claim(F8, edge) {
            return (true, true);
        }
        if edge == Edge::Press {
            self.held.insert(F8, Owner::Native);
        }
        (false, false)
    }

    pub fn consume_click(&mut self) -> bool {
        self.claim(LEFT, Edge::Press)
    }

    // A native click participates in the same gesture as mapped controls.
    pub fn begin_mouse(&mut self) -> bool {
        if self.contacts() >= MAX_CONTACTS {
            self.rejected += 1;
            return false;
        }
        self.mouse_reserved = true;
        true
    }

    pub fn end_mouse(&mut self) {
        self.mouse_reserved = false;
    }

    fn emit(&self, contact: Contact, out: &mut Vec<Output>) {
        if let Some(target) = self.target {
            out.push(Output {
                route: target.route,
                contact,
            });
        }
    }

    fn position(&self, element: usize) -> Option<usize> {
        self.active.iter().position(|(id, _)| *id == element)
    }

    fn slot(&self) -> Option<Role> {
        if self.mouse_reserved && self.contacts() >= MAX_CONTACTS - 1 {
            return None;
        }
        [Role::Movement, Role::Attack]
            .into_iter()
            .chain((0..(MAX_CONTACTS - 2) as u8).map(Role::Additional))
            .find(|slot| {
                self.active
                    .iter()
                    .all(|(_, g)| g.touch().is_none_or(|t| t.slot != *slot))
            })
    }

    fn group_available(&self, element: usize) -> bool {
        let Some(group) = &self.elements[element].group_id else {
            return true;
        };
        !self
            .active
            .iter()
            .any(|(i, _)| *i != element && self.elements[*i].group_id.as_ref() == Some(group))
    }

    pub fn deadline(&self) -> Option<Nanos> {
        self.active
            .iter()
            .filter_map(|(_, g)| match g {
                Gesture::Pulse(_, deadline) | Gesture::TapOrAim(deadline) => Some(*deadline),
                _ => None,
            })
            .min()
    }

    pub fn tick(&mut self, now: Nanos, out: &mut Vec<Output>) {
        let mut i = 0;
        let mut aim_started = false;
        while i < self.active.len() {
            match self.active[i].1 {
                Gesture::Pulse(touch, deadline) if now >= deadline => {
                    self.active.remove(i);
                    self.emit(Contact::Up(touch.slot, touch.point), out);
                    continue;
                }
                Gesture::TapOrAim(deadline) if now >= deadline => {
                    self.active[i].1 = Gesture::Waiting(None);
                    aim_started = true;
                }
                _ => {}
            }
            i += 1;
        }
        if aim_started {
            self.update_aims(out);
        }
    }

    fn tap(&mut self, element: usize, now: Nanos, out: &mut Vec<Output>) -> bool {
        let Some((target, slot)) = self
            .target
            .zip(self.slot().filter(|_| self.position(element).is_none()))
        else {
            return false;
        };
        let point = target.canvas.position(self.elements[element].shape.point());
        // TapAim resolves a short press on release, so it still needs a timer.
        let control = &self.elements[element];
        let touch = Touch { slot, point };
        let earliest = now.saturating_add(PULSE);
        let gesture = if control.single_tap || control.shape.kind() == ElementKind::TapAim {
            Gesture::Pulse(touch, earliest)
        } else {
            Gesture::Held(touch, earliest)
        };
        self.active.push((element, gesture));
        self.emit(Contact::Down(slot, point), out);
        true
    }

    // A second real press must not get lost behind a short tap's timer.
    // Finish only its predecessor (or the pulse on the same grouped stick).
    fn finish_pulse(&mut self, element: usize, out: &mut Vec<Output>) {
        let group = &self.elements[element].group_id;
        if let Some(i) = self.active.iter().position(|(id, g)| {
            matches!(g, Gesture::Pulse(..))
                && (*id == element || (group.is_some() && self.elements[*id].group_id == *group))
        }) && let (_, Gesture::Pulse(touch, _)) = self.active.remove(i)
        {
            self.emit(Contact::Up(touch.slot, touch.point), out);
        }
    }

    fn movement(&mut self, element: usize, out: &mut Vec<Output>) -> bool {
        let Some(target) = self.target else {
            return false;
        };
        let Shape::MoveStick { center, radius, .. } = self.elements[element].shape else {
            return false;
        };
        let held = |action| {
            self.elements[element]
                .shape
                .binding(action)
                .and_then(|binding| binding.physical())
                .and_then(|key| self.held.get(&key))
                .is_some_and(|owner| *owner == Owner::Mapped(element, action)) as u8
                as f64
        };
        let dx = held(Action::Right) - held(Action::Left);
        let dy = held(Action::Down) - held(Action::Up);
        let len = dx.hypot(dy);
        let active = self.position(element);
        if len == 0.0 {
            if let Some(i) = active {
                let (_, g) = self.active.remove(i);
                let touch = g.touch().unwrap();
                self.emit(Contact::Up(touch.slot, touch.point), out);
            }
            return true;
        }
        let center = target.canvas.position(center);
        let r = radius * target.canvas.short();
        let point = [center[0] + dx / len * r, center[1] + dy / len * r];
        let slot = if let Some(i) = active {
            let previous = self.active[i].1.touch().unwrap();
            if previous.point == point {
                return true;
            }
            self.active[i].1 = Gesture::Moving(Touch { point, ..previous });
            previous.slot
        } else {
            let Some(slot) = self.slot().filter(|_| self.group_available(element)) else {
                return false;
            };
            self.active
                .push((element, Gesture::Moving(Touch { slot, point })));
            self.emit(Contact::Down(slot, center), out);
            slot
        };
        self.emit(Contact::Move(slot, point), out);
        true
    }

    fn block(&mut self, element: usize) {
        for owner in self.held.values_mut() {
            if matches!(*owner, Owner::Mapped(id, _) if id == element) {
                *owner = Owner::Blocked;
            }
        }
    }

    // Android CANCEL alone hides the guide but can strand the gadget off
    // centre. Complete an active drag at its original DOWN on the same
    // route. Pending taps and waits have no Android pointer to release.
    pub fn recenter_tap_aims(&self, out: &mut Vec<Output>) {
        let Some(target) = self.target.filter(|_| !self.linear_aim) else {
            return;
        };
        for &(element, gesture) in &self.active {
            if let Gesture::Aiming(touch, _) = gesture
                && let Shape::TapAim { center, .. } = self.elements[element].shape
            {
                let origin = target.canvas.position(center);
                self.emit(Contact::Recenter(touch.slot, origin), out);
            }
        }
    }

    // Android CANCEL affects the entire gesture. Keep unrelated holds on
    // this route, including the original contact slots. Never replay a pulse.
    // Focus, profile and transport changes always go through reset() instead.
    fn retire_aims(&mut self, mut end: AimEnd, out: &mut Vec<Output>) {
        let cancel = self
            .active
            .iter()
            .any(|(_, g)| matches!(g, Gesture::Aiming(..)));
        // Inside the player ring the Android drag ends, but the held key
        // keeps its anchor until a clear exit or release. Leaving the canvas
        // must still disarm the gadget, even while waiting in the ring.
        if matches!(end, AimEnd::Suspend(None))
            && self.active.iter().any(|(element, gesture)| {
                matches!(gesture, Gesture::Aiming(..) | Gesture::Waiting(Some(_)))
                    && matches!(self.elements[*element].shape, Shape::TapAim { .. })
            })
        {
            end = AimEnd::Cancel;
        }
        if cancel {
            self.recenter_tap_aims(out);
            self.emit(Contact::Cancel, out);
        }
        let mut i = 0;
        while i < self.active.len() {
            let (element, gesture) = self.active[i];
            match (gesture, end) {
                (Gesture::Moving(touch), _) if cancel => {
                    let center = self.elements[element].shape.point();
                    let origin = self.target.unwrap().canvas.position(center);
                    self.emit(Contact::Down(touch.slot, origin), out);
                    self.emit(Contact::Move(touch.slot, touch.point), out);
                }
                (Gesture::Held(touch, _), _) if cancel => {
                    self.emit(Contact::Down(touch.slot, touch.point), out);
                }
                (Gesture::Pulse(..), _) if cancel => {
                    self.active.remove(i);
                    continue;
                }
                (Gesture::Aiming(..) | Gesture::Waiting(_), AimEnd::Suspend(anchor)) if cancel => {
                    self.active[i].1 = Gesture::Waiting(anchor);
                }
                (g, AimEnd::Cancel) if g.aiming() => {
                    self.block(element);
                    self.active.remove(i);
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
    }

    pub fn aiming(&self) -> bool {
        self.active
            .iter()
            .any(|(_, g)| matches!(g, Gesture::Aiming(..) | Gesture::Waiting(_)))
    }

    /// Crossing the cancel edge is a discrete transition. A later motion
    /// sample in the same frame must not replace it.
    pub fn can_coalesce_motion(&self, cursor: Point) -> bool {
        self.aiming()
            && self.target.is_some_and(|t| {
                t.canvas.normalize(cursor).is_some() && !crate::aim::cancel_edge(t.canvas, cursor)
            })
    }

    pub fn crossing_center(&self, cursor: Point) -> bool {
        let Some(target) = self.target else {
            return false;
        };
        self.active.iter().any(|(_, g)| {
            let Gesture::Aiming(_, origin) = g else {
                return false;
            };
            if self.linear_aim {
                crate::aim::neutral(target.canvas, *origin, cursor)
            } else {
                crate::aim::over_player(target.canvas, *origin, cursor)
            }
        })
    }

    fn update_aims(&mut self, out: &mut Vec<Output>) {
        let Some(target) = self.target else {
            return;
        };
        let Some(cursor) = self.cursor else {
            return;
        };
        // A fresh press at the edge waits for the pointer to move back in.
        // A still pointer must not start a drag on a timer or tracking update.
        if crate::aim::cancel_edge(target.canvas, cursor) {
            return;
        }
        let mut i = 0;
        while i < self.active.len() {
            let (element, gesture) = self.active[i];
            i += 1;
            if !matches!(gesture, Gesture::Waiting(_) | Gesture::Aiming(..)) {
                continue;
            }
            let shape = &self.elements[element].shape;
            let (origin, radius, sensitivity) = shape.aim_geometry().unwrap();
            let center = target.canvas.position(shape.point());
            let origin = self.player.unwrap_or_else(|| match gesture {
                Gesture::Aiming(_, previous) | Gesture::Waiting(Some(previous)) => previous,
                _ => target.canvas.position(origin),
            });
            if let Gesture::Waiting(Some(anchor)) = gesture {
                // Tracking alone must never re-arm a stationary pointer.
                // If the player moved, also require a clear exit there.
                if !crate::aim::can_resume(target.canvas, anchor, cursor) {
                    continue;
                }
                if origin != anchor && !crate::aim::can_resume(target.canvas, origin, cursor) {
                    self.active[i - 1].1 = Gesture::Waiting(Some(origin));
                    continue;
                }
            }
            let project = if self.linear_aim {
                crate::aim::linear
            } else if self.calibrated_fhd && target.canvas.size == [1920., 1080.] {
                crate::aim::full_hd
            } else {
                crate::aim::displacement
            };
            let Some([dx, dy]) = project(target.canvas, origin, cursor, radius, sensitivity) else {
                if matches!(gesture, Gesture::Aiming(..)) {
                    self.retire_aims(AimEnd::Suspend((!self.linear_aim).then_some(origin)), out);
                    return;
                }
                if !self.linear_aim {
                    self.active[i - 1].1 = Gesture::Waiting(Some(origin));
                }
                continue;
            };
            let point = crate::aim::stick_endpoint(target.canvas, center, [dx, dy]);
            let slot = if let Some(touch) = gesture.touch() {
                if touch.point == point {
                    self.active[i - 1].1 = Gesture::Aiming(touch, origin);
                    continue;
                }
                touch.slot
            } else if let Some(slot) = self.slot() {
                self.emit(Contact::Down(slot, center), out);
                slot
            } else {
                self.rejected += 1;
                self.active.remove(i - 1);
                self.block(element);
                i -= 1;
                continue;
            };
            self.active[i - 1].1 = Gesture::Aiming(Touch { point, slot }, origin);
            self.emit(Contact::Move(slot, point), out);
        }
    }

    pub fn player(&self) -> Option<Point> {
        self.player
    }

    /// Reproject a held aim even when the pointer itself has not moved.
    pub fn set_player(&mut self, point: Option<Point>, out: &mut Vec<Output>) {
        self.sample(self.cursor, point, out);
    }

    pub fn cursor(&mut self, point: Option<Point>, out: &mut Vec<Output>) {
        self.sample(point, self.player, out);
    }

    /// Apply both coordinates before generating any contact. A transient
    /// projection of the new cursor against the previous frame could cancel
    /// the gesture or commit a throw at the wrong distance.
    pub fn sample(&mut self, point: Option<Point>, player: Option<Point>, out: &mut Vec<Output>) {
        let Some(target) = self.target else {
            return;
        };
        let next = point.filter(|p| target.canvas.normalize(*p).is_some());
        let player = player.filter(|p| target.canvas.normalize(*p).is_some());
        let moved = self.cursor != next;
        if !moved && self.player == player {
            return;
        }
        self.player = player;
        if self.cursor.is_some() && next.is_none() && !self.mouse_reserved {
            self.retire_aims(AimEnd::Suspend(None), out);
        }
        self.cursor = next;
        // Like Tab, retire the held bindings, including pending tap/aim
        // timers. Returning from the edge must not confirm or re-arm them.
        if moved && point.is_some_and(|p| crate::aim::cancel_edge(target.canvas, p)) {
            self.retire_aims(AimEnd::Cancel, out);
            return;
        }
        self.update_aims(out);
    }

    pub fn button(
        &mut self,
        key: Physical,
        edge: Edge,
        now: Nanos,
        modified: bool,
        native_touch: bool,
        out: &mut Vec<Output>,
    ) -> bool {
        self.tick(now, out);
        if edge == Edge::Release {
            let Some(owner) = self.held.remove(&key) else {
                return self.target.is_some();
            };
            if let Owner::Mapped(element, action) = owner {
                match action {
                    Action::Aim => {
                        if let Some(i) = self.position(element) {
                            let (_, gesture) = self.active.remove(i);
                            match gesture {
                                Gesture::Aiming(touch, _) => {
                                    self.emit(Contact::Move(touch.slot, touch.point), out);
                                    self.emit(Contact::Up(touch.slot, touch.point), out);
                                }
                                Gesture::TapOrAim(_) => {
                                    if !self.tap(element, now, out) {
                                        self.rejected += 1;
                                    }
                                }
                                Gesture::Waiting(_) => {}
                                Gesture::Moving(_) | Gesture::Pulse(..) | Gesture::Held(..) => {
                                    unreachable!()
                                }
                            }
                        }
                    }
                    Action::Quick => {
                        if let Some(i) = self.position(element)
                            && let Gesture::Held(touch, earliest) = self.active[i].1
                        {
                            if now < earliest {
                                self.active[i].1 = Gesture::Pulse(touch, earliest);
                            } else {
                                self.active.remove(i);
                                self.emit(Contact::Up(touch.slot, touch.point), out);
                            }
                        }
                    }
                    _ => {
                        if !self.movement(element, out) {
                            self.block(element);
                        }
                    }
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
        if self.target.is_some() && !modified {
            if key == TAB && self.active.iter().any(|(_, g)| g.aiming()) {
                self.retire_aims(AimEnd::Cancel, out);
                owner = Owner::Blocked;
            } else if let Some((element, action)) = self.index.get(&key).copied() {
                owner = Owner::Blocked;
                let kind = self.elements[element].shape.kind();
                if !native_touch {
                    self.finish_pulse(element, out);
                }
                if native_touch {
                    self.native_conflicts += 1;
                } else if !self.group_available(element) {
                    self.group_conflicts += 1;
                } else {
                    self.held.insert(key, Owner::Mapped(element, action));
                    let admitted = match kind {
                        ElementKind::Move => self.movement(element, out),
                        ElementKind::Tap => self.tap(element, now, out),
                        ElementKind::TapAim => {
                            let Shape::TapAim { hold_ms, .. } = self.elements[element].shape else {
                                unreachable!()
                            };
                            if self.position(element).is_none() {
                                self.active.push((
                                    element,
                                    Gesture::TapOrAim(
                                        now.saturating_add(u64::from(hold_ms) * 1_000_000),
                                    ),
                                ));
                                true
                            } else {
                                false
                            }
                        }
                        ElementKind::Aim => {
                            if self.cursor.is_some() && self.position(element).is_none() {
                                self.active.push((element, Gesture::Waiting(None)));
                                self.update_aims(out);
                                return true;
                            }
                            false
                        }
                    };
                    if admitted {
                        owner = Owner::Mapped(element, action);
                    } else if self.slot().is_none() {
                        self.rejected += 1;
                    }
                }
            }
        }
        self.held.insert(key, owner);
        owner != Owner::Native
    }
}
