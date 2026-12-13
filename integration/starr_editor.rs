//! Draft operations and the logical layout shared by input and rendering.
use starr_core::{localized, msg};
use std::collections::{HashSet, VecDeque};

use starr_core::{
    fps::{Corner, Font as FpsFont, Settings as FpsSettings, parse_color},
    geometry::{Canvas, FULL, Point, Reference, in_unit},
    profile::{Action, Binding, Kind, Physical},
    profiles::{Clipboard, Element, ElementKind, Group, Layout, Shape, Store, valid_name},
    viewport::Zoom,
};

use super::starr_overlay::{Frame, Rect, Tone};

pub const BADGE: Rect = Rect([14.0, 12.0, 94.0, 34.0]);
const HISTORY: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Open,
    Reload,
    Save,
    SaveAnyway,
    ReviewSave,
    ToggleBadge,
    ToggleControls,
    PlaceAimOrigin,
    Fps(FpsCommand),
    ZoomStep(i32),
    ResetZoom,
    SwitchTapAim,
    ToggleSingleTap,
    Close,
    Back,
    Copy,
    Paste,
    Undo,
    Remove,
    BeginAdd(ElementKind),
    Smart,
    Toggle,
    Bind(Action),
    Clear(Action),
    Transfer,
    Text(Field),
    Profiles,
    NewProfile,
    NewSmart,
    ChooseProfile(usize),
    Select(usize),
    Scroll(i32),
    Dock,
    ToggleList,
    Group,
    NewGroup,
    Canvas,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FpsCommand {
    Open,
    Visible,
    Transparent,
    Corner(Corner),
    Font(FpsFont),
    Color,
    Save,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Field {
    Element,
    Profile,
    Find,
    X,
    Y,
    OriginX,
    OriginY,
    Radius,
    Sensitivity,
    Hold,
    FpsColor,
}

pub struct Text {
    pub field: Field,
    pub value: String,
    pub preedit: String,
}

struct Drag {
    before: Layout,
    start: Point,
    origin: Option<String>,
}

pub struct SaveWarning {
    text: String,
    next: Option<(String, usize, Action)>,
    canvas: bool,
}

pub struct Draft {
    pub store: Store,
    base: Store,
    pub selected: HashSet<String>,
    primary: Option<String>,
    pub capture: Option<Action>,
    conflict: Option<Binding>,
    pub text: Option<Text>,
    pub message: String,
    add: Option<ElementKind>,
    aim_origin_pick: bool,
    drag: Option<Drag>,
    pub confirm_close: bool,
    pub save_warning: Option<SaveWarning>,
    pub confirm_reload: bool,
    pub can_reload: bool,
    pub fps: Option<FpsSettings>,
    area: Option<Option<Point>>,
    profiles: bool,
    list: bool,
    dock_left: bool,
    offset: usize,
    search: String,
    history: VecDeque<(Vec<Layout>, String)>,
    pub focus: usize,
}

impl Draft {
    pub fn new(store: &Store) -> Self {
        Self {
            store: store.clone(),
            base: store.clone(),
            selected: HashSet::new(),
            primary: None,
            capture: None,
            conflict: None,
            text: None,
            message: String::new(),
            add: None,
            aim_origin_pick: false,
            drag: None,
            confirm_close: false,
            save_warning: None,
            confirm_reload: false,
            can_reload: false,
            fps: None,
            area: None,
            profiles: false,
            list: true,
            dock_left: false,
            offset: 0,
            search: String::new(),
            history: VecDeque::new(),
            focus: 0,
        }
    }

    pub fn active(&self) -> &Layout {
        self.store.active()
    }

    fn primary_index(&self) -> Option<usize> {
        self.active()
            .elements
            .iter()
            .position(|e| self.primary.as_ref() == Some(&e.id))
    }

    fn primary(&self) -> Option<&Element> {
        self.active().elements.get(self.primary_index()?)
    }

    fn select(&mut self, i: usize, extend: bool) {
        let Some(id) = self.active().elements.get(i).map(|e| e.id.clone()) else {
            return;
        };
        if !extend {
            self.selected.clear();
        }
        if extend && self.selected.remove(&id) {
            self.primary = self
                .active()
                .elements
                .iter()
                .find(|e| self.selected.contains(&e.id))
                .map(|e| e.id.clone());
        } else {
            self.selected.insert(id.clone());
            self.primary = Some(id);
        }
    }

    fn select_ids(&mut self, ids: Vec<String>) {
        self.primary = ids.first().cloned();
        self.selected = ids.into_iter().collect();
    }

    fn clear_selection(&mut self) {
        self.select_ids(Vec::new());
    }

    pub fn confirm_save(&mut self, display: [u32; 2]) -> bool {
        let mut missing = self
            .store
            .profiles
            .iter()
            .filter(|layout| {
                layout.id == self.store.active_profile
                    || !self.base.profiles.iter().any(|old| old == *layout)
            })
            .flat_map(|layout| {
                layout
                    .elements
                    .iter()
                    .enumerate()
                    .flat_map(move |(i, element)| {
                        element
                            .shape
                            .slots()
                            .iter()
                            .filter(|slot| element.shape.binding(**slot).is_none())
                            .map(move |slot| (layout, i, element, *slot))
                    })
            });
        let missing_first = missing.next();
        let canvas = self.active().canvas(display).is_none();
        let warning = if let Some((layout, i, element, slot)) = missing_first {
            let count = 1 + missing.count();
            Some(SaveWarning {
                text: localized!(
                    "Слотов без привязки — {count}. «{}» · {}. Элементы с пустыми слотами останутся выключенными.",
                    "Unassigned slots — {count}. “{}” · {}. Controls with missing bindings will stay disabled.",
                    element.label(),
                    element.shape.slot_title(slot)
                ),
                next: Some((layout.id.clone(), i, slot)),
                canvas,
            })
        } else if canvas || !self.active().elements.iter().any(|element| element.enabled) {
            Some(SaveWarning {
                text: if canvas {
                    msg::REVIEW_BOUNDS.get()
                } else {
                    msg::NO_ENABLED.get()
                }
                .into(),
                next: None,
                canvas,
            })
        } else {
            None
        };
        self.focus = 0;
        self.save_warning = warning;
        self.save_warning.is_none()
    }

    fn review_save(&mut self) {
        let Some(warning) = self.save_warning.take() else {
            return;
        };
        if let Some((profile, index, slot)) = warning.next {
            if self.store.active_profile != profile {
                let _ = self.change(|store| {
                    store.active_profile = profile;
                    Ok(())
                });
            }
            self.select(index, false);
            self.search.clear();
            self.list = true;
            self.profiles = false;
            self.offset = index;
            self.capture = Some(slot);
            self.focus = 0;
            self.message = msg::PRESS_KEY_HINT.get().into();
        } else if warning.canvas {
            self.area = Some(None);
            self.message = msg::TOP_LEFT_PROMPT.get().into();
        }
    }

    pub fn dirty(&self) -> bool {
        self.store != self.base
    }

    fn record(&mut self, before: Store) {
        if before == self.store {
            return;
        }
        self.history
            .push_back((before.profiles, before.active_profile));
        if self.history.len() > HISTORY {
            self.history.pop_front();
        }
    }

    fn change(&mut self, f: impl FnOnce(&mut Store) -> Result<(), String>) -> Result<(), String> {
        let before = self.store.clone();
        let result = f(&mut self.store).and_then(|()| self.store.encoded().map(|_| ()));
        if result.is_err() {
            self.store = before;
        } else {
            self.record(before);
        }
        result
    }

    fn undo(&mut self) {
        if let Some((profiles, active)) = self.history.pop_back() {
            self.store.profiles = profiles;
            self.store.active_profile = active;
            self.clear_selection();
            self.message = msg::UNDONE.get().into();
        }
    }

    pub fn cancel_interaction(&mut self) -> bool {
        let mut cancelled = self.capture.take().is_some() || self.text.take().is_some();
        self.conflict = None;
        self.text = None;
        if let Some(drag) = self.drag.take() {
            *self.store.active_mut() = drag.before;
            cancelled = true;
        }
        cancelled |= self.add.take().is_some();
        cancelled |= std::mem::take(&mut self.aim_origin_pick);
        cancelled |= self.area.take().is_some();
        if cancelled {
            self.message.clear();
        }
        cancelled
    }

    pub fn limit_scroll(&mut self, max: usize) {
        self.offset = self.offset.min(max);
    }

    pub fn canvas(&self, logical: [u32; 2]) -> Canvas {
        let crop = self.active().reference.map_or(FULL, |r| r.crop);
        let [w, h] = logical.map(f64::from);
        Canvas {
            origin: [w * crop.origin[0], h * crop.origin[1]],
            size: [w * crop.size[0], h * crop.size[1]],
        }
    }

    fn area_reference(&mut self, display: [u32; 2], crop: Canvas) -> Result<(), String> {
        self.change(|s| {
            s.active_mut().reference = Some(Reference { display, crop });
            Ok(())
        })?;
        self.area = None;
        self.message = msg::CANVAS_CONFIRMED.get().into();
        Ok(())
    }

    pub fn binding(&mut self, key: Physical, kind: Kind, modified: bool) {
        let Some(slot) = self.capture else {
            return;
        };
        if modified || self.conflict.is_some() {
            return;
        }
        // A modifier alone is a prefix to a shortcut.
        if [29, 42, 54, 56, 97, 100, 125, 126].contains(&key.0) {
            return;
        }
        let Some(binding) = Binding::from_physical(kind, key).filter(|b| slot.accepts(b)) else {
            self.message = msg::RESERVED.get().into();
            return;
        };
        let Some(id) = self.primary.clone() else {
            return;
        };
        match self.change(|s| {
            s.active_mut()
                .assign(&id, slot, Some(binding.clone()), false)
        }) {
            Ok(()) => {
                self.capture = None;
                self.message = msg::ASSIGNED.get().into();
            }
            Err(error) => {
                self.conflict = Some(binding);
                self.message = error;
            }
        }
    }

    pub fn has_conflict(&self) -> bool {
        self.conflict.is_some()
    }

    pub fn clear_text(&mut self) {
        if let Some(text) = &mut self.text {
            text.value.clear();
        }
    }

    pub fn edit_text(&mut self, input: Option<&str>, backspace: bool) {
        let Some(text) = &mut self.text else {
            return;
        };
        if backspace {
            text.value.pop();
        }
        if let Some(input) = input.filter(|t| !t.chars().any(char::is_control)) {
            if text.value.len() + input.len() <= 192 {
                text.value.push_str(input);
            }
        }
    }

    pub fn commit_text(&mut self) {
        let Some(text) = self.text.take() else {
            return;
        };
        let value = text.value.trim();
        let field = text.field;
        let result = match field {
            Field::FpsColor => match (parse_color(value), self.fps.as_mut()) {
                (Some(color), Some(fps)) => {
                    fps.color = color;
                    fps.transparent = false;
                    Ok(())
                }
                _ => Err(msg::HEX_INPUT.get().into()),
            },
            Field::Find => {
                self.search = value.to_lowercase();
                self.offset = 0;
                Ok(())
            }
            Field::Profile | Field::Element if !valid_name(value) => {
                Err(msg::BAD_NAME.get().into())
            }
            Field::Profile => self.change(|s| {
                s.active_mut().name = value.into();
                Ok(())
            }),
            _ => {
                let Some(i) = self.primary_index() else {
                    return;
                };
                self.change(|s| {
                    let element = &mut s.active_mut().elements[i];
                    if field == Field::Element {
                        if value != element.label() {
                            element.name = value.into();
                        }
                        return Ok(());
                    }
                    set_number(&mut element.shape, field, value)
                })
            }
        };
        match result {
            Ok(()) => self.message.clear(),
            Err(error) => {
                self.message = error;
                self.text = Some(text);
            }
        }
    }

    fn text_value(&self, field: Field) -> String {
        if let Some(text) = &self.text
            && text.field == field
        {
            return text.value.clone();
        }
        match field {
            Field::Profile => self.active().label().to_owned(),
            Field::Find => self.search.clone(),
            _ => {
                let Some(element) = self.primary() else {
                    return String::new();
                };
                if field == Field::Element {
                    return element.label().to_owned();
                }
                let shape = &element.shape;
                let number = match (shape, field) {
                    (_, Field::X) => shape.point()[0],
                    (_, Field::Y) => shape.point()[1],
                    (_, Field::Radius) => shape.radius(),
                    (
                        Shape::AimStick { origin, .. } | Shape::TapAim { origin, .. },
                        Field::OriginX,
                    ) => origin[0],
                    (
                        Shape::AimStick { origin, .. } | Shape::TapAim { origin, .. },
                        Field::OriginY,
                    ) => origin[1],
                    (Shape::TapAim { hold_ms, .. }, Field::Hold) => return hold_ms.to_string(),
                    (
                        Shape::AimStick { sensitivity, .. } | Shape::TapAim { sensitivity, .. },
                        Field::Sensitivity,
                    ) => {
                        return format!("{sensitivity:.2}");
                    }
                    _ => return String::new(),
                };
                format!("{:.2}", number * 100.0)
            }
        }
    }

    pub fn command(
        &mut self,
        command: Command,
        clipboard: &mut Option<Clipboard>,
        point: Option<Point>,
        display: [u32; 2],
        extend: bool,
    ) {
        self.message.clear();
        self.aim_origin_pick = false;
        if self.capture.is_some()
            && !matches!(command, Command::Transfer | Command::Back | Command::Close)
        {
            return;
        }
        let result = match command {
            Command::Open
            | Command::Reload
            | Command::Save
            | Command::SaveAnyway
            | Command::ToggleBadge
            | Command::ToggleControls
            | Command::Fps(_)
            | Command::ZoomStep(_)
            | Command::ResetZoom
            | Command::Close => return,
            Command::ReviewSave => {
                self.review_save();
                Ok(())
            }
            Command::Back => {
                self.cancel_interaction();
                self.confirm_close = false;
                self.confirm_reload = false;
                self.save_warning = None;
                Ok(())
            }
            Command::Undo => {
                self.undo();
                Ok(())
            }
            Command::Copy => Clipboard::copy(self.active(), &self.selected).map(|data| {
                *clipboard = Some(data);
                self.message = localized!(
                    "Скопировано элементов: {}",
                    "Controls copied · {}",
                    self.selected.len()
                );
            }),
            Command::Paste => (|| {
                let data = clipboard.as_ref().ok_or(msg::COPY_FIRST.get())?;
                let mut pasted = None;
                self.change(|s| {
                    pasted = Some(data.paste(s.active_mut(), point)?);
                    Ok(())
                })?;
                let pasted = pasted.unwrap();
                self.message = if pasted.missing.is_empty() {
                    localized!(
                        "Вставлено элементов: {}",
                        "Controls pasted · {}",
                        pasted.ids.len()
                    )
                } else {
                    localized!(
                        "Вставлено: {} · Назначьте {}",
                        "Pasted · {} · Assign {}",
                        pasted.ids.len(),
                        pasted.missing.join(", ")
                    )
                };
                self.select_ids(pasted.ids);
                self.offset = self
                    .active()
                    .elements
                    .len()
                    .saturating_sub(self.selected.len());
                Ok(())
            })(),
            Command::Remove => {
                let selected = self.selected.clone();
                let result = self.change(|s| {
                    s.active_mut()
                        .elements
                        .retain(|e| !selected.contains(&e.id));
                    Ok(())
                });
                self.clear_selection();
                result
            }
            Command::BeginAdd(kind) => {
                self.add = Some(kind);
                self.message = msg::PLACE_CONTROL.get().into();
                Ok(())
            }
            Command::PlaceAimOrigin => {
                self.area = None;
                self.add = None;
                self.aim_origin_pick = true;
                self.message = msg::PICK_CENTER.get().into();
                Ok(())
            }
            Command::Smart => {
                let mut ids = Vec::new();
                let result = self.change(|s| {
                    ids = s.active_mut().add_smart()?;
                    Ok(())
                });
                if result.is_ok() {
                    if ids.is_empty() {
                        self.message = msg::ALREADY_SMART.get().into();
                    } else {
                        self.search.clear();
                        self.offset = self.active().elements.len().saturating_sub(ids.len());
                        self.select_ids(ids);
                        self.message = msg::SMART_ADDED.get().into();
                    }
                }
                result
            }
            Command::Bind(slot) => {
                self.capture = Some(slot);
                self.focus = 0;
                self.message = localized!(
                    "Нажмите кнопку · {} · Esc для отмены",
                    "Press a key · {} · Esc to cancel",
                    slot.title()
                );
                Ok(())
            }
            Command::Clear(slot) => self.slot_change(slot, None, false),
            Command::Transfer => {
                let result = match (self.capture, self.conflict.clone()) {
                    (Some(slot), Some(binding)) => self.slot_change(slot, Some(binding), true),
                    _ => Ok(()),
                };
                if result.is_ok() {
                    self.capture = None;
                    self.conflict = None;
                }
                result
            }
            Command::Text(field) => {
                let value = self.text_value(field);
                self.text = Some(Text {
                    field,
                    value,
                    preedit: String::new(),
                });
                Ok(())
            }
            Command::Select(i) => {
                self.select(i, extend);
                Ok(())
            }
            Command::Scroll(delta) => {
                self.offset = self.offset.saturating_add_signed(delta as isize);
                Ok(())
            }
            Command::Dock => {
                self.dock_left = !self.dock_left;
                Ok(())
            }
            Command::ToggleList => {
                self.list = !self.list;
                Ok(())
            }
            Command::Profiles => {
                self.profiles = !self.profiles;
                self.offset = 0;
                Ok(())
            }
            Command::NewProfile | Command::NewSmart => {
                let reference = self.active().reference;
                let result = self.change(|s| {
                    let mut profile = if command == Command::NewSmart
                        && s.active().package != starr_core::GAME_PACKAGE
                    {
                        Layout::application(&s.active().package, reference)
                    } else if command == Command::NewSmart {
                        // Use the live size for a fresh Smart layout, without
                        // reinterpreting a crop measured on this same canvas.
                        let reference = if starr_core::profiles::Preset::for_display(display)
                            .is_some()
                            && reference.is_none_or(|r| r.display != display)
                        {
                            Some(Reference {
                                display,
                                crop: FULL,
                            })
                        } else {
                            reference
                        };
                        Layout::smart(reference)
                    } else {
                        Layout::empty(msg::NEW_LAYOUT.get(), reference)
                    };
                    profile.package.clone_from(&s.active().package);
                    profile.name = s.available_name(&profile.name);
                    s.active_profile.clone_from(&profile.id);
                    s.profiles.push(profile);
                    Ok(())
                });
                self.clear_selection();
                self.offset = 0;
                result
            }
            Command::ChooseProfile(i) => {
                if let Some(id) = self.store.profiles.get(i).map(|p| p.id.clone()) {
                    self.change(|s| {
                        s.active_profile = id;
                        Ok(())
                    })
                    .unwrap_or_else(|e| self.message = e);
                    self.clear_selection();
                    self.profiles = false;
                    self.offset = 0;
                    self.search.clear();
                }
                Ok(())
            }
            Command::ToggleSingleTap => self.on_element(|element| {
                if element.shape.kind() != ElementKind::Tap {
                    return Err(msg::SELECT_TAP.get().into());
                }
                element.single_tap = !element.single_tap;
                Ok(())
            }),
            Command::SwitchTapAim => self.on_element(|element| {
                element.single_tap = false;
                element.shape = match element.shape.clone() {
                    Shape::Tap { point, binding } => Shape::TapAim {
                        center: point,
                        origin: starr_core::aim::DEFAULT_ORIGIN,
                        radius: 0.07,
                        sensitivity: 1.0,
                        hold_ms: starr_core::profiles::DEFAULT_HOLD_MS,
                        binding,
                    },
                    Shape::TapAim {
                        center, binding, ..
                    } => Shape::Tap {
                        point: center,
                        binding,
                    },
                    _ => return Err(msg::SELECT_TAP.get().into()),
                };
                Ok(())
            }),
            Command::Toggle => self.on_element(|e| {
                e.enabled = !e.enabled;
                if e.enabled && !e.shape.ready() {
                    return Err(msg::ASSIGN_ALL.get().into());
                }
                Ok(())
            }),
            Command::Group => {
                let Some(element) = self.primary() else {
                    return;
                };
                let layout = self.active();
                let next = match &element.group_id {
                    None => layout.groups.first(),
                    Some(id) => layout
                        .groups
                        .iter()
                        .position(|group| &group.id == id)
                        .and_then(|i| layout.groups.get(i + 1)),
                }
                .map(|g| g.id.clone());
                let selected = self.selected.clone();
                self.change(|s| {
                    for element in &mut s.active_mut().elements {
                        if selected.contains(&element.id) {
                            element.group_id.clone_from(&next);
                        }
                    }
                    Ok(())
                })
            }
            Command::NewGroup => {
                let selected = self.selected.clone();
                self.change(|s| {
                    let layout = s.active_mut();
                    let group = Group::new(&localized!(
                        "Группа {}",
                        "Group {}",
                        layout.groups.len() + 1
                    ));
                    for element in &mut layout.elements {
                        if selected.contains(&element.id) {
                            element.group_id = Some(group.id.clone());
                        }
                    }
                    layout.groups.push(group);
                    Ok(())
                })
            }
            Command::Canvas => {
                self.area = Some(None);
                self.message = msg::TOP_LEFT_PROMPT.get().into();
                Ok(())
            }
            Command::Full => self.area_reference(display, FULL),
        };
        if let Err(error) = result {
            self.message = error;
        }
    }

    fn slot_change(
        &mut self,
        slot: Action,
        binding: Option<Binding>,
        transfer: bool,
    ) -> Result<(), String> {
        let id = self.primary.clone().ok_or(msg::SELECT_ELEMENT.get())?;
        self.change(|s| s.active_mut().assign(&id, slot, binding, transfer))
    }

    fn on_element(
        &mut self,
        f: impl FnOnce(&mut Element) -> Result<(), String>,
    ) -> Result<(), String> {
        let i = self.primary_index().ok_or(msg::SELECT_ELEMENT.get())?;
        self.change(|s| f(&mut s.active_mut().elements[i]))
    }

    pub fn can_zoom(&self) -> bool {
        self.area.is_none()
            && !self.aim_origin_pick
            && self.fps.is_none()
            && self.text.is_none()
            && self.capture.is_none()
            && !self.dragging()
            && !self.confirm_close
            && !self.confirm_reload
            && self.save_warning.is_none()
    }

    pub fn measuring_canvas(&self) -> bool {
        self.area.is_some()
    }

    pub fn fps_command(&mut self, command: FpsCommand) {
        if command == FpsCommand::Cancel {
            self.fps = None;
            self.text = None;
            self.message.clear();
            self.focus = 0;
            return;
        }
        if self.fps.is_none() {
            return;
        }
        if self.text.is_some() && command != FpsCommand::Color {
            self.commit_text();
            if self.text.is_some() {
                return;
            }
        }
        let fps = self.fps.as_mut().unwrap();
        self.message.clear();
        match command {
            FpsCommand::Visible => fps.enabled = !fps.enabled,
            FpsCommand::Transparent => fps.transparent = !fps.transparent,
            FpsCommand::Corner(corner) => fps.corner = corner,
            FpsCommand::Font(font) => fps.font = font,
            FpsCommand::Color => {
                let [r, g, b] = fps.color;
                self.text = Some(Text {
                    field: Field::FpsColor,
                    value: format!("#{r:02X}{g:02X}{b:02X}"),
                    preedit: String::new(),
                });
            }
            _ => {}
        }
    }

    pub fn press_canvas(
        &mut self,
        position: Point,
        logical: [u32; 2],
        display: [u32; 2],
        extend: bool,
    ) {
        if self.fps.is_some()
            || self.capture.is_some()
            || self.confirm_close
            || self.confirm_reload
            || self.save_warning.is_some()
        {
            return;
        }
        if let Some(first) = self.area {
            let at = [
                position[0] / f64::from(logical[0]),
                position[1] / f64::from(logical[1]),
            ];
            if in_unit(at) {
                if let Some(origin) = first {
                    let crop = Canvas {
                        origin,
                        size: [at[0] - origin[0], at[1] - origin[1]],
                    };
                    if let Err(error) = self.area_reference(display, crop) {
                        self.message = error;
                    }
                } else {
                    self.area = Some(Some(at));
                    self.message = msg::BOTTOM_RIGHT_PROMPT.get().into();
                }
            }
            return;
        }
        let canvas = self.canvas(logical);
        let Some(point) = canvas.normalize(position) else {
            return;
        };
        if std::mem::take(&mut self.aim_origin_pick) {
            let result = self.on_element(|element| {
                let origin = element
                    .shape
                    .aim_origin_mut()
                    .ok_or(msg::SELECT_AIM.get())?;
                *origin = point;
                Ok(())
            });
            self.message = result.map_or_else(|error| error, |()| msg::ORIGIN_SET.get().into());
            return;
        }
        if let Some(kind) = self.add {
            let mut element = Element::template(kind, [0.5, 0.5]);
            let ids = vec![element.id.clone()];
            let id_set = ids.iter().cloned().collect();
            let result = self.change(|s| {
                element.group_id = None;
                s.active_mut().elements.push(element);
                s.active_mut()
                    .move_elements(&id_set, [point[0] - 0.5, point[1] - 0.5])
            });
            match result {
                Ok(()) => {
                    self.add = None;
                    self.select_ids(ids);
                    self.message.clear();
                    self.offset = self.active().elements.len().saturating_sub(1);
                }
                Err(error) => self.message = error,
            }
            return;
        }
        let close = |p: Point| {
            let p = canvas.position(p);
            (position[0] - p[0]).hypot(position[1] - p[1]) <= 18.0
        };
        let origin = self.primary().and_then(|e| match e.shape {
            Shape::AimStick { origin, .. } | Shape::TapAim { origin, .. }
                if close(origin) && !close(e.shape.point()) =>
            {
                Some(e.id.clone())
            }
            _ => None,
        });
        if origin.is_none() {
            let elements = &self.active().elements;
            let primary = self.primary.as_deref().filter(|_| !extend);
            let hit = primary
                .and_then(|id| {
                    elements
                        .iter()
                        .position(|e| e.id == id && close(e.shape.point()))
                })
                .or_else(|| elements.iter().rposition(|e| close(e.shape.point())));
            let Some(i) = hit else {
                if !extend {
                    self.clear_selection();
                }
                return;
            };
            let already = self.selected.contains(&self.active().elements[i].id);
            if extend || !already {
                self.select(i, extend);
            }
            if extend {
                return;
            }
        }
        self.drag = Some(Drag {
            before: self.active().clone(),
            start: point,
            origin,
        });
    }

    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn drag(&mut self, position: Point, logical: [u32; 2], release: bool) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        let canvas = self.canvas(logical);
        let point: Point = std::array::from_fn(|i| {
            ((position[i] - canvas.origin[i]) / canvas.size[i]).clamp(0.0, 1.0 - 1e-12)
        });
        let layout = self.store.active_mut();
        if let Some(id) = &drag.origin {
            for (element, before) in layout.elements.iter_mut().zip(&drag.before.elements) {
                if &element.id == id
                    && let (
                        Shape::AimStick { origin, .. } | Shape::TapAim { origin, .. },
                        Shape::AimStick { origin: old, .. } | Shape::TapAim { origin: old, .. },
                    ) = (&mut element.shape, &before.shape)
                {
                    *origin = std::array::from_fn(|i| {
                        (old[i] + point[i] - drag.start[i]).clamp(0.0, 1.0 - 1e-12)
                    });
                    break;
                }
            }
        } else {
            for (element, before) in layout.elements.iter_mut().zip(&drag.before.elements) {
                if self.selected.contains(&element.id) {
                    *element.shape.point_mut() = before.shape.point();
                }
            }
            let delta = std::array::from_fn(|i| point[i] - drag.start[i]);
            if let Err(error) = layout.move_elements(&self.selected, delta) {
                self.message = error;
            }
        }
        if release {
            let mut previous = self.store.clone();
            *previous.active_mut() = drag.before;
            self.record(previous);
        } else {
            self.drag = Some(drag);
        }
    }

    pub fn frame(
        &self,
        logical: [u32; 2],
        display: [u32; 2],
        pending: bool,
        fps_pending: bool,
        badge_visible: bool,
        controls_visible: bool,
        zoom: Zoom,
        zoom_available: bool,
        binding_label: impl Fn(&Binding) -> String,
    ) -> Frame {
        let mut frame = Frame::default();
        let [w, h] = logical.map(f64::from);
        if let Some(fps) = self.fps {
            return self.fps_frame([w, h], zoom, fps, fps_pending);
        }
        let active = self.active();
        frame.editing = true;
        frame.panel(Rect([12.0, 12.0, (w - 24.0).max(0.0), 43.0]));
        frame.button(
            Rect([21.0, 19.0, 92.0, 29.0]),
            msg::PROFILES.get(),
            Command::Profiles,
            Tone::Normal,
        );
        if w >= 640.0 {
            let reserved = if w >= 1080.0 {
                846.0
            } else if w >= 800.0 {
                624.0
            } else {
                560.0
            };
            frame.caption(
                [125.0, 40.0],
                16.0,
                ellipsis(active.label(), ((w - reserved).max(0.0) / 9.0) as usize),
            );
        }
        frame.button(
            Rect([w - 244.0, 19.0, 108.0, 29.0]),
            msg::SAVE.get(),
            Command::Save,
            Tone::Accent,
        );
        frame.button(
            Rect([w - 128.0, 19.0, 103.0, 29.0]),
            msg::CANCEL.get(),
            Command::Close,
            Tone::Normal,
        );
        let badge_title = if badge_visible {
            msg::HIDE_BADGE.get()
        } else {
            msg::SHOW_BADGE.get()
        };
        if w >= 640.0 {
            frame.button(
                Rect([w - 431.0, 19.0, 179.0, 29.0]),
                badge_title,
                Command::ToggleBadge,
                Tone::Normal,
            );
        }
        if w >= 800.0 {
            frame.button(
                Rect([w - 507.0, 19.0, 67.0, 29.0]),
                "FPS",
                Command::Fps(FpsCommand::Open),
                Tone::Normal,
            );
        }
        let controls_title = if controls_visible {
            msg::HIDE_HINTS.get()
        } else {
            msg::SHOW_HINTS.get()
        };
        let controls_tone = if controls_visible {
            Tone::Accent
        } else {
            Tone::Normal
        };
        if w >= 1080.0 {
            frame.button(
                Rect([w - 744.0, 19.0, 229.0, 29.0]),
                controls_title,
                Command::ToggleControls,
                controls_tone,
            );
        }
        if self.profiles || self.list {
            self.inspector(
                &mut frame,
                logical,
                badge_title,
                (controls_title, controls_tone),
                &binding_label,
            );
        }
        let x = 20.0;
        frame.button(
            Rect([x, 65.0, 115.0, 28.0]),
            if self.list {
                msg::HIDE_PANEL.get()
            } else {
                msg::ELEMENTS.get()
            },
            Command::ToggleList,
            Tone::Normal,
        );
        if self.area.is_some() {
            frame.button(
                Rect([x + 124.0, 65.0, 132.0, 28.0]),
                msg::FULL_CANVAS.get(),
                Command::Full,
                Tone::Accent,
            );
            frame.button(
                Rect([x + 264.0, 65.0, 68.0, 28.0]),
                msg::BACK.get(),
                Command::Back,
                Tone::Normal,
            );
        } else {
            frame.button(
                Rect([x + 124.0, 65.0, 132.0, 28.0]),
                msg::CHECK_CANVAS.get(),
                Command::Canvas,
                Tone::Normal,
            );
        }
        if zoom_available && self.area.is_none() {
            let at = if w >= 740.0 { x + 264.0 } else { x };
            let y = if w >= 740.0 { 65.0 } else { 100.0 };
            frame.button(
                Rect([at, y, 34.0, 28.0]),
                "−",
                Command::ZoomStep(-1),
                Tone::Normal,
            );
            frame.button(
                Rect([at + 38.0, y, 59.0, 28.0]),
                &format!("{}%", zoom.percent()),
                Command::ResetZoom,
                Tone::Normal,
            );
            frame.button(
                Rect([at + 101.0, y, 34.0, 28.0]),
                "+",
                Command::ZoomStep(1),
                Tone::Normal,
            );
        }
        let dock_x = x + if zoom_available { 407.0 } else { 264.0 };
        if self.list && w - 312.0 >= dock_x + 142.0 && self.area.is_none() {
            frame.button(
                Rect([dock_x, 65.0, 142.0, 28.0]),
                if self.dock_left {
                    msg::PANEL_RIGHT.get()
                } else {
                    msg::PANEL_LEFT.get()
                },
                Command::Dock,
                Tone::Normal,
            );
        }
        if self.can_reload && self.area.is_none() {
            frame.button(
                Rect([x + 124.0, 100.0, 142.0, 28.0]),
                msg::RELOAD_PROFILE.get(),
                Command::Reload,
                Tone::Accent,
            );
        }
        let canvas = self.canvas(logical);
        frame.zoom = zoom;
        frame.canvas = Some(zoom.preview_canvas(canvas, logical));
        if let Some(Some(point)) = self.area {
            frame.origin = Some(zoom.preview_point([w * point[0], h * point[1]], logical));
        }
        if self.area.is_none() {
            for element in &active.elements {
                let selected = self.selected.contains(&element.id);
                let mut label = element
                    .shape
                    .slots()
                    .iter()
                    .map(|slot| {
                        element
                            .shape
                            .binding(*slot)
                            .map_or_else(|| "—".into(), &binding_label)
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                if !element.enabled {
                    label = localized!("{label} · выкл.", "{label} · off");
                }
                let at = zoom.preview_point(canvas.position(element.shape.point()), logical);
                if (0.0..w).contains(&at[0]) && (0.0..h).contains(&at[1]) {
                    frame.mark(
                        at,
                        element.shape.radius() * canvas.short() * zoom.factor(),
                        ellipsis(element.label(), 22),
                        label,
                        element.shape.kind(),
                        selected,
                    );
                }
            }
            if let Some(element) = self.primary()
                && let Some((origin, _, _)) = element.shape.aim_geometry()
            {
                frame.origin = Some(zoom.preview_point(canvas.position(origin), logical));
            }
        }
        let (status, might_wrap) = if pending {
            (msg::SAVING_PROFILE.get().into(), false)
        } else if let Some(text) = &self.text {
            (
                localized!(
                    "{}{}  ·  Enter применить  ·  Esc отменить",
                    "{}{}  ·  Enter to apply  ·  Esc to cancel",
                    text.value,
                    text.preedit
                ),
                true,
            )
        } else if !self.message.is_empty() {
            (self.message.clone(), true)
        } else if active.canvas(display).is_none() {
            (msg::CONFIRM_BOUNDS.get().into(), false)
        } else if starr_core::profiles::Preset::ALL
            .iter()
            .any(|preset| preset.id() == active.id)
        {
            (msg::COPY_HINT.get().into(), true)
        } else {
            (msg::NAVIGATION.get().into(), false)
        };
        frame.status.clone_from(&status);
        let max = ((w - 52.0) / 7.5).max(5.0) as usize;
        let lines = if might_wrap {
            wrap(&status, max)
        } else {
            vec![ellipsis(&status, max)]
        };
        let visible = &lines[..lines.len().min(3)];
        let columns = visible
            .iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0);
        let width = (columns as f64 * 7.5 + 24.0).min(w - 24.0);
        let top = h - 24.0 - 19.0 * visible.len() as f64;
        frame.panel(Rect([12.0, top, width, h - top - 8.0]));
        for (i, line) in visible.iter().enumerate() {
            frame.caption([23.0, top + 20.0 + 19.0 * i as f64], 14.0, line);
        }
        if let Some(warning) = &self.save_warning {
            let width = (w - 24.0).min(510.0);
            let x = (w - width) / 2.0;
            let y = (h / 2.0 - 70.0).max(10.0);
            let lines = wrap(&warning.text, ((width - 30.0) / 7.5) as usize);
            let height = 88.0 + 20.0 * lines.len() as f64;
            frame.status.clone_from(&warning.text);
            frame.buttons.clear();
            frame.panel(Rect([x, y, width, height]));
            frame.caption([x + 15.0, y + 26.0], 16.0, msg::REVIEW_LAYOUT.get());
            for (i, line) in lines.into_iter().enumerate() {
                frame.caption([x + 15.0, y + 52.0 + 20.0 * i as f64], 14.0, line);
            }
            let half = (width - 38.0) / 2.0;
            frame.button(
                Rect([x + 15.0, y + height - 42.0, half, 30.0]),
                if warning.next.is_some() {
                    msg::ASSIGN_KEY.get()
                } else if warning.canvas {
                    msg::CHECK_CANVAS.get()
                } else {
                    msg::TO_EDITOR.get()
                },
                Command::ReviewSave,
                Tone::Accent,
            );
            frame.button(
                Rect([x + 23.0 + half, y + height - 42.0, half, 30.0]),
                msg::SAVE_ANYWAY.get(),
                Command::SaveAnyway,
                Tone::Normal,
            );
        } else if self.confirm_close || self.confirm_reload {
            let x = (w / 2.0 - 165.0).max(12.0);
            let y = h / 2.0 - 55.0;
            frame.buttons.clear();
            frame.panel(Rect([x, y, 330.0, 100.0]));
            frame.caption([x + 16.0, y + 29.0], 16.0, msg::DISCARD.get());
            frame.button(
                Rect([x + 16.0, y + 48.0, 139.0, 33.0]),
                if self.confirm_reload {
                    msg::RELOAD.get()
                } else {
                    msg::CLOSE.get()
                },
                if self.confirm_reload {
                    Command::Reload
                } else {
                    Command::Close
                },
                Tone::Normal,
            );
            frame.button(
                Rect([x + 164.0, y + 48.0, 149.0, 33.0]),
                msg::CONTINUE.get(),
                Command::Back,
                Tone::Accent,
            );
        } else if self.capture.is_some() {
            let x = (w / 2.0 - 170.0).max(12.0);
            let y = h / 2.0 - 39.0;
            frame.buttons.clear();
            frame.panel(Rect([x, y, 340.0, 84.0]));
            frame.caption(
                [x + 14.0, y + 25.0],
                16.0,
                if self.conflict.is_some() {
                    msg::MOVE_BINDING.get()
                } else {
                    msg::PRESS_KEY.get()
                },
            );
            frame.button(
                Rect([x + 14.0, y + 40.0, 112.0, 30.0]),
                msg::CANCEL.get(),
                Command::Back,
                Tone::Normal,
            );
            if self.conflict.is_some() {
                frame.button(
                    Rect([x + 135.0, y + 40.0, 148.0, 30.0]),
                    msg::MOVE.get(),
                    Command::Transfer,
                    Tone::Accent,
                );
            }
        }
        if pending {
            frame.buttons.clear();
        }
        frame.focus = (self.focus != 0).then(|| {
            self.focus
                .saturating_sub(1)
                .min(frame.buttons.len().saturating_sub(1))
        });
        frame
    }

    fn fps_frame(&self, [w, h]: Point, zoom: Zoom, fps: FpsSettings, pending: bool) -> Frame {
        let mut frame = Frame::default();
        frame.editing = true;
        frame.zoom = zoom;
        let width = w.min(420.0) - 24.0;
        let row = ((h - 24.0) / 9.0).min(28.0);
        let x = (w - width) / 2.0;
        let y = (h - 9.0 * row) / 2.0;
        frame.panel(Rect([x, y, width, row * 9.0]));
        frame.caption([x + 12.0, y + row - 5.0], 16.0, msg::FPS_COUNTER.get());
        let half = (width - 30.0) / 2.0;
        let pair = |frame: &mut Frame, i, controls: [(&str, FpsCommand, bool); 2]| {
            for (column, (title, command, active)) in controls.into_iter().enumerate() {
                frame.button(
                    Rect([
                        x + 12.0 + column as f64 * (half + 6.0),
                        y + i as f64 * row,
                        half,
                        row - 3.0,
                    ]),
                    title,
                    Command::Fps(command),
                    if active { Tone::Accent } else { Tone::Normal },
                );
            }
        };
        pair(
            &mut frame,
            1,
            [
                (msg::SHOW_FPS.get(), FpsCommand::Visible, fps.enabled),
                (
                    msg::TRANSPARENT.get(),
                    FpsCommand::Transparent,
                    fps.transparent,
                ),
            ],
        );
        pair(
            &mut frame,
            2,
            [
                (
                    msg::TOP_LEFT.get(),
                    FpsCommand::Corner(Corner::TopLeft),
                    fps.corner == Corner::TopLeft,
                ),
                (
                    msg::TOP_RIGHT.get(),
                    FpsCommand::Corner(Corner::TopRight),
                    fps.corner == Corner::TopRight,
                ),
            ],
        );
        pair(
            &mut frame,
            3,
            [
                (
                    msg::BOTTOM_LEFT.get(),
                    FpsCommand::Corner(Corner::BottomLeft),
                    fps.corner == Corner::BottomLeft,
                ),
                (
                    msg::BOTTOM_RIGHT.get(),
                    FpsCommand::Corner(Corner::BottomRight),
                    fps.corner == Corner::BottomRight,
                ),
            ],
        );
        let [r, g, b] = fps.color;
        let (color, active) = self.text.as_ref().map_or_else(
            || {
                (
                    localized!(
                        "Цвет фона · #{r:02X}{g:02X}{b:02X}",
                        "Background color · #{r:02X}{g:02X}{b:02X}"
                    ),
                    false,
                )
            },
            |text| {
                let entered = format!("{}{}", text.value, text.preedit);
                (
                    localized!(
                        "Цвет фона · {}",
                        "Background color · {}",
                        ellipsis(&entered, 20)
                    ),
                    true,
                )
            },
        );
        frame.button(
            Rect([x + 12.0, y + 4.0 * row, width - 24.0, row - 3.0]),
            &color,
            Command::Fps(FpsCommand::Color),
            if active { Tone::Accent } else { Tone::Normal },
        );
        pair(
            &mut frame,
            5,
            [
                (
                    "Noto Sans",
                    FpsCommand::Font(FpsFont::Sans),
                    fps.font == FpsFont::Sans,
                ),
                (
                    "Noto Sans Bold",
                    FpsCommand::Font(FpsFont::Bold),
                    fps.font == FpsFont::Bold,
                ),
            ],
        );
        pair(
            &mut frame,
            6,
            [
                (
                    "Noto Sans Mono",
                    FpsCommand::Font(FpsFont::Mono),
                    fps.font == FpsFont::Mono,
                ),
                (
                    "Noto Serif",
                    FpsCommand::Font(FpsFont::Serif),
                    fps.font == FpsFont::Serif,
                ),
            ],
        );
        pair(
            &mut frame,
            7,
            [
                (msg::APPLY.get(), FpsCommand::Save, true),
                (msg::CANCEL.get(), FpsCommand::Cancel, false),
            ],
        );
        frame.status = if pending {
            frame.buttons.clear();
            msg::SAVING_SETTINGS.get().into()
        } else if !self.message.is_empty() {
            self.message.clone()
        } else if active {
            msg::ENTER_HINT.get().into()
        } else {
            msg::HEX_HINT.get().into()
        };
        frame.caption(
            [x + 12.0, y + 9.0 * row - 6.0],
            12.0,
            ellipsis(&frame.status, ((width - 24.0) / 6.5) as usize),
        );
        frame.focus = (self.focus > 0 && self.focus <= frame.buttons.len()).then(|| self.focus - 1);
        frame
    }

    fn inspector(
        &self,
        frame: &mut Frame,
        logical: [u32; 2],
        badge_title: &str,
        (controls_title, controls_tone): (&str, Tone),
        binding_label: &impl Fn(&Binding) -> String,
    ) {
        let [w, h] = logical.map(f64::from);
        let width = 300.0_f64.min(w * 0.48);
        let x = if self.dock_left {
            12.0
        } else {
            w - width - 12.0
        };
        let body = width - 20.0;
        // Keep the first inspector row clear of the toolbar on portrait windows.
        let mut y = if w < 640.0 || self.dock_left {
            136.0
        } else {
            70.0
        };
        frame.panel(Rect([x, y, width, (h - y - 58.0).max(40.0)]));
        let x = x + 10.0;
        let row = |frame: &mut Frame, y: &mut f64, title: &str, action, tone| {
            frame.button(Rect([x, *y, body, 24.0]), title, action, tone);
            *y += 27.0;
        };
        y += 9.0;
        if self.profiles {
            if w < 1080.0 {
                row(
                    frame,
                    &mut y,
                    controls_title,
                    Command::ToggleControls,
                    controls_tone,
                );
            }
            row(
                frame,
                &mut y,
                msg::FPS_COUNTER.get(),
                Command::Fps(FpsCommand::Open),
                Tone::Normal,
            );
            if w < 640.0 {
                row(
                    frame,
                    &mut y,
                    badge_title,
                    Command::ToggleBadge,
                    Tone::Normal,
                );
            }
            row(
                frame,
                &mut y,
                msg::CREATE_LAYOUT.get(),
                Command::NewProfile,
                Tone::Accent,
            );
            row(
                frame,
                &mut y,
                msg::CREATE_SMART.get(),
                Command::NewSmart,
                Tone::Normal,
            );
            row(
                frame,
                &mut y,
                msg::RENAME.get(),
                Command::Text(Field::Profile),
                Tone::Normal,
            );
            self.rows(
                frame,
                &mut y,
                x,
                body,
                h - 85.0,
                self.store
                    .profiles
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (i, p.label(), p.id == self.store.active_profile)),
                true,
            );
            return;
        }
        let third = (body - 8.0) / 3.0;
        for (i, (kind, title)) in [
            (ElementKind::Move, msg::ADD_STICK.get()),
            (ElementKind::Tap, msg::ADD_TAP.get()),
            (ElementKind::Aim, msg::ADD_AIM.get()),
        ]
        .into_iter()
        .enumerate()
        {
            frame.button(
                Rect([x + i as f64 * (third + 4.0), y, third, 25.0]),
                title,
                Command::BeginAdd(kind),
                Tone::Normal,
            );
        }
        y += 28.0;
        let half = (body - 4.0) / 2.0;
        frame.button(
            Rect([x, y, half, 24.0]),
            msg::ADD_TAP_AIM.get(),
            Command::BeginAdd(ElementKind::TapAim),
            Tone::Normal,
        );
        frame.button(
            Rect([x + half + 4.0, y, half, 24.0]),
            msg::ADD_SMART.get(),
            Command::Smart,
            Tone::Normal,
        );
        y += 27.0;
        for (i, (title, action)) in [
            (msg::COPY.get(), Command::Copy),
            (msg::PASTE.get(), Command::Paste),
            (msg::UNDO.get(), Command::Undo),
        ]
        .into_iter()
        .enumerate()
        {
            frame.button(
                Rect([x + i as f64 * (third + 4.0), y, third, 24.0]),
                title,
                action,
                Tone::Normal,
            );
        }
        y += 28.0;
        let find = if self.search.is_empty() {
            msg::SEARCH.get().into()
        } else {
            localized!("Поиск · {}", "Search · {}", self.search)
        };
        row(
            frame,
            &mut y,
            &find,
            Command::Text(Field::Find),
            Tone::Normal,
        );
        let primary = self.primary();
        let properties = primary.map_or(0.0, |_| 260.0);
        let list_end = (h - 84.0 - properties).max(y + 33.0);
        self.rows(
            frame,
            &mut y,
            x,
            body,
            list_end,
            self.active()
                .elements
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    self.search.is_empty() || e.label().to_lowercase().contains(&self.search)
                })
                .map(|(i, e)| (i, e.label(), self.selected.contains(&e.id))),
            false,
        );
        let Some(element) = primary.filter(|_| h - y > 115.0) else {
            return;
        };
        let half = (body - 4.0) / 2.0;
        frame.button(
            Rect([x, y, half, 24.0]),
            if element.enabled {
                msg::ENABLED.get()
            } else {
                msg::ENABLE.get()
            },
            Command::Toggle,
            if element.enabled {
                Tone::Accent
            } else {
                Tone::Normal
            },
        );
        frame.button(
            Rect([x + half + 4.0, y, half, 24.0]),
            msg::DELETE.get(),
            Command::Remove,
            Tone::Normal,
        );
        y += 27.0;
        row(
            frame,
            &mut y,
            &localized!("Имя · {}", "Name · {}", ellipsis(element.label(), 22)),
            Command::Text(Field::Element),
            Tone::Normal,
        );
        let group = self
            .active()
            .groups
            .iter()
            .find(|g| Some(&g.id) == element.group_id.as_ref());
        frame.button(
            Rect([x, y, half, 24.0]),
            &ellipsis(group.map_or(msg::NO_GROUP.get(), |g| g.label()), 16),
            Command::Group,
            Tone::Normal,
        );
        frame.button(
            Rect([x + half + 4.0, y, half, 24.0]),
            msg::ADD_GROUP.get(),
            Command::NewGroup,
            Tone::Normal,
        );
        y += 27.0;
        match element.shape.kind() {
            ElementKind::Tap => {
                let mode = if element.single_tap {
                    msg::TAP_PULSE
                } else {
                    msg::TAP_HELD
                };
                row(
                    frame,
                    &mut y,
                    mode.get(),
                    Command::ToggleSingleTap,
                    Tone::Normal,
                );
                row(
                    frame,
                    &mut y,
                    msg::ADD_AIM_TO_TAP.get(),
                    Command::SwitchTapAim,
                    Tone::Normal,
                );
            }
            ElementKind::TapAim => row(
                frame,
                &mut y,
                msg::TAP_ONLY.get(),
                Command::SwitchTapAim,
                Tone::Normal,
            ),
            _ => {}
        }
        let mut fields = vec![(Field::X, "X"), (Field::Y, "Y")];
        if element.shape.radius() > 0.0 {
            fields.push((Field::Radius, msg::RADIUS.get()));
        }
        if element.shape.aim_geometry().is_some() {
            row(
                frame,
                &mut y,
                msg::PICK_ORIGIN.get(),
                Command::PlaceAimOrigin,
                Tone::Normal,
            );
            fields.extend([
                (Field::OriginX, msg::ORIGIN_X.get()),
                (Field::OriginY, msg::ORIGIN_Y.get()),
                (Field::Sensitivity, msg::SENSITIVITY.get()),
            ]);
        }
        if element.shape.kind() == ElementKind::TapAim {
            fields.push((Field::Hold, msg::HOLD_MS.get()));
        }
        for pair in fields.chunks(2) {
            for (i, (field, label)) in pair.iter().enumerate() {
                frame.button(
                    Rect([x + i as f64 * (half + 4.0), y, half, 24.0]),
                    &format!("{label} · {}", self.text_value(*field)),
                    Command::Text(*field),
                    Tone::Normal,
                );
            }
            y += 26.0;
        }
        for slot in element.shape.slots() {
            let binding = element.shape.binding(*slot);
            let value = binding.map_or_else(|| msg::ASSIGN.get().into(), binding_label);
            let title = format!("{} · {value}", element.shape.slot_title(*slot));
            frame.button(
                Rect([x, y, body - 30.0, 24.0]),
                &ellipsis(&title, (body / 8.0) as usize),
                Command::Bind(*slot),
                Tone::Normal,
            );
            if binding.is_some() {
                frame.button(
                    Rect([x + body - 26.0, y, 26.0, 24.0]),
                    "×",
                    Command::Clear(*slot),
                    Tone::Normal,
                );
            }
            y += 26.0;
        }
    }

    fn rows<'a>(
        &self,
        frame: &mut Frame,
        y: &mut f64,
        x: f64,
        width: f64,
        end: f64,
        rows: impl Iterator<Item = (usize, &'a str, bool)>,
        profiles: bool,
    ) {
        let count = (((end - *y - 26.0) / 25.0).floor() as usize).max(1);
        let rows: Vec<_> = rows.collect();
        let max = rows.len().saturating_sub(count);
        frame.scroll_max = max;
        let offset = self.offset.min(max);
        for (i, title, selected) in rows.iter().skip(offset).take(count) {
            let action = if profiles {
                Command::ChooseProfile(*i)
            } else {
                Command::Select(*i)
            };
            frame.button(
                Rect([x, *y, width, 23.0]),
                &ellipsis(title, (width / 8.0) as usize),
                action,
                if *selected { Tone::Accent } else { Tone::Row },
            );
            *y += 25.0;
        }
        if offset != 0 || count < rows.len() {
            frame.button(
                Rect([x, *y, 64.0, 22.0]),
                msg::UP.get(),
                Command::Scroll(-1),
                Tone::Normal,
            );
            frame.button(
                Rect([x + 69.0, *y, 64.0, 22.0]),
                msg::DOWN.get(),
                Command::Scroll(1),
                Tone::Normal,
            );
            frame.caption(
                [x + 145.0, *y + 16.0],
                13.0,
                format!("{} / {}", offset + 1, rows.len()),
            );
            *y += 25.0;
        }
    }
}

fn set_number(shape: &mut Shape, field: Field, value: &str) -> Result<(), String> {
    if let (Shape::TapAim { hold_ms, .. }, Field::Hold) = (&mut *shape, field) {
        *hold_ms = value
            .parse()
            .ok()
            .filter(|n| starr_core::profiles::HOLD_MS.contains(n))
            .ok_or(msg::HOLD_RANGE.get())?;
        return Ok(());
    }
    let n: f64 = value
        .replace(',', ".")
        .parse()
        .map_err(|_| msg::NUMBER.get())?;
    let p = n / 100.0;
    match (shape, field) {
        (
            Shape::MoveStick { center, .. }
            | Shape::AimStick { center, .. }
            | Shape::TapAim { center, .. }
            | Shape::Tap { point: center, .. },
            Field::X,
        ) => center[0] = p,
        (
            Shape::MoveStick { center, .. }
            | Shape::AimStick { center, .. }
            | Shape::TapAim { center, .. }
            | Shape::Tap { point: center, .. },
            Field::Y,
        ) => center[1] = p,
        (
            Shape::MoveStick { radius, .. }
            | Shape::AimStick { radius, .. }
            | Shape::TapAim { radius, .. },
            Field::Radius,
        ) => *radius = p,
        (Shape::AimStick { origin, .. } | Shape::TapAim { origin, .. }, Field::OriginX) => {
            origin[0] = p
        }
        (Shape::AimStick { origin, .. } | Shape::TapAim { origin, .. }, Field::OriginY) => {
            origin[1] = p
        }
        (
            Shape::AimStick { sensitivity, .. } | Shape::TapAim { sensitivity, .. },
            Field::Sensitivity,
        ) => *sensitivity = n,
        _ => return Err(msg::NO_FIELD.get().into()),
    }
    Ok(())
}

pub fn ellipsis(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.into()
    } else {
        value
            .chars()
            .take(max.saturating_sub(1))
            .chain(['…'])
            .collect()
    }
}

fn wrap(value: &str, max: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in value.split_whitespace() {
        let line = lines.last_mut().unwrap();
        if !line.is_empty() && line.chars().count() + word.chars().count() + 1 > max {
            lines.push(ellipsis(word, max));
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(&ellipsis(word, max));
        }
    }
    lines
}
