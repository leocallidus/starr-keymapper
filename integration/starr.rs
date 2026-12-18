//! Starr's hooks into the task presenter. All contact decisions run on its Wayland thread.
use super::{
    App, Contact as PointerContact, InputEvent, PresenterError, TaskObjectId, TouchAction,
    Transform, fixed_16_16, input, monotonic_timestamp_nanos,
    starr_accessible::Accessible,
    starr_editor::{self as editor, Draft, FpsCommand},
    starr_overlay::{FPS_SIZE, Frame, Overlay, Rect},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use smithay_client_toolkit::seat::{SeatState, pointer::PointerData};
use starr_core::{
    aim::Motion,
    apps::{Action as AppAction, Applications},
    localized, msg,
};
use starr_core::{
    control::{self, Command, Failure, Reply, TRANSFER_CHUNK, TransferKind},
    fps::{Font as FpsFont, Settings as FpsSettings},
    geometry::{Canvas, Point, rescale_point},
    mapper::{Contact, Edge, Output, Role, Route, Target},
    multi::MultiMapper,
    profile::{Binding, F8, Kind, LEFT, Physical, Profile},
    profiles::{self, Clipboard, Store},
    viewport::Zoom,
};
use std::{
    cell::Cell,
    collections::HashMap,
    fs::File,
    io::Read,
    os::fd::{AsRawFd, RawFd},
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{self, Receiver, SyncSender},
    },
    time::{Duration, Instant, SystemTime},
};
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    protocol::{wl_pointer, wl_surface::WlSurface},
};
use wayland_protocols::wp::viewporter::client::wp_viewport::WpViewport;
use xkbcommon::xkb;

// The install-time probe and the actual direct input encoder must agree.
const _: () = assert!(starr_core::INPUT_ABI == droidloom_input_protocol::PROTOCOL_MAJOR);
const EDITOR_KEY: Physical = Physical(67);
const MIDDLE: Physical = Physical(274);
#[cfg(feature = "starr-probe")]
const PACKAGE: &str = starr_core::PROBE_PACKAGE;
#[cfg(not(feature = "starr-probe"))]
const PACKAGE: &str = starr_core::GAME_PACKAGE;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
struct Window {
    route: Route,
    logical: [u32; 2],
    display: [u32; 2],
    scale: u32,
    usable: bool,
}

impl Window {
    fn pixel(self, point: (f64, f64)) -> Point {
        rescale_point([point.0, point.1], self.logical, self.display)
    }
}

#[derive(Clone, Copy)]
struct AimCursor {
    route: Route,
    point: Point,
}

impl AimCursor {
    fn at(self, target: Target) -> Option<Point> {
        (self.route == target.route).then_some(self.point)
    }
}

impl Dispatch<wl_pointer::WlPointer, PointerData> for App {
    fn event(
        app: &mut Self,
        pointer: &wl_pointer::WlPointer,
        event: wl_pointer::Event,
        data: &PointerData,
        conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if app.pointer.as_ref() == Some(pointer) {
            // Keyboard events may be dispatched before SCTK hands over the
            // pending pointer frame. Capture the cursor when Wayland sends it.
            match &event {
                wl_pointer::Event::Enter {
                    surface,
                    surface_x,
                    surface_y,
                    ..
                } => {
                    app.starr.pointer_object = app.task_for_surface(surface);
                    app.starr.aim_cursor =
                        app.starr_cursor_sample(app.starr.pointer_object, (*surface_x, *surface_y));
                }
                wl_pointer::Event::Motion {
                    surface_x,
                    surface_y,
                    ..
                } => {
                    app.starr.aim_cursor =
                        app.starr_cursor_sample(app.starr.pointer_object, (*surface_x, *surface_y));
                }
                wl_pointer::Event::Leave { surface, .. }
                    if app.starr.pointer_object == app.task_for_surface(surface) =>
                {
                    app.starr.pointer_object = None;
                    app.starr.aim_cursor = None;
                }
                _ => {}
            }
        }
        <SeatState as Dispatch<_, _, Self>>::event(app, pointer, event, data, conn, qh);
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ViewSettings {
    show_badge: bool,
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self { show_badge: true }
    }
}

fn load_view<T: Default + serde::de::DeserializeOwned>(
    profile_path: &std::path::Path,
    name: &str,
) -> Result<T, String> {
    let file = match File::open(profile_path.with_file_name(name)) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(T::default());
        }
        Err(error) => return Err(error.to_string()),
    };
    let mut bytes = Vec::new();
    file.take(1025)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > 1024 {
        return Err(msg::UI_LIMIT.get().into());
    }
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

fn load_fps(game: &std::path::Path, package: &str) -> FpsSettings {
    starr_core::apps::layout_path(game, package)
        .and_then(|path| load_view(&path, "fps.json"))
        .unwrap_or_else(|error| {
            eprintln!("Starr {package} fps.json: {error}");
            FpsSettings::default()
        })
}

struct ViewWrite {
    change: ViewChange,
    result: Receiver<Result<(), String>>,
    reply: Option<(u64, SyncSender<Reply>)>,
}

#[derive(Clone, Copy)]
enum ViewChange {
    Badge(ViewSettings),
    Fps(FpsSettings),
    Controls(ControlsSettings),
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ControlsSettings {
    enabled: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct ControlsFrame {
    window: Window,
    canvas: Canvas,
    revision: u64,
    keymap_revision: u64,
    group: u32,
    badge: bool,
    fps: Option<Rect>,
}

struct ControlsOverlay {
    snapshot: ControlsFrame,
    overlay: Option<Overlay>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FpsSurface {
    object: TaskObjectId,
    scale: u32,
    offset: [i32; 2],
    font: FpsFont,
}

struct Edit {
    window: Window,
    id: u64,
    draft: Draft,
    zoom: Zoom,
    pan: Option<(Point, Zoom)>,
    wheel: f64,
}

struct Saved {
    result: Result<(), String>,
    actual: Result<Option<Store>, String>,
}

struct Save {
    reply: Option<(u64, SyncSender<Reply>)>,
    edit_id: Option<u64>,
    result: Receiver<Saved>,
}

struct Export {
    revision: u64,
    request: u64,
    reply: SyncSender<Reply>,
    result: Receiver<Result<(Vec<u8>, String), String>>,
}

struct Transfer {
    id: u64,
    revision: u64,
    data: Vec<u8>,
    hash: String,
    size: usize,
    index: usize,
    expires: Instant,
    import: bool,
}

#[derive(Default, Serialize)]
struct Counters {
    resets: u64,
    transport_failures: u64,
    stale: u64,
    profile_errors: u64,
    conflicts: u64,
    binding_conflicts: u64,
    pasted: u64,
    move_coalesced: u64,
}

struct GadgetReset {
    route: Route,
    // Android CANCEL hides the guide but does not release Brawl Stars'
    // gadget button, leaving it stuck at the last stick position. Complete
    // the return with real pointer UPs at each recentred origin.
    releases: Vec<(Role, Point)>,
    pending: Vec<Output>,
    earliest: Instant,
    deadline: Instant,
    frame: u64,
}

pub(super) struct Starr {
    service: Option<control::Service>,
    droidloom_version: String,
    session: u64,
    legacy: Profile,
    target: String,
    applications: Applications,
    motion: Motion,
    store: Arc<Store>,
    stored_revision: Option<u64>,
    canvas: Cell<Option<([u32; 2], Option<Canvas>)>>,
    path: Option<PathBuf>,
    profile_error: Option<String>,
    selected: Option<Route>,
    reason: starr_core::i18n::Text,
    mapper: MultiMapper,
    tracker: super::layers::starr_ring::Tracker,
    out: Vec<Output>,
    presented: u64,
    presented_at: u64,
    gadget_reset: Option<GadgetReset>,
    modifier: bool,
    ctrl: bool,
    shift: bool,
    keymap: Option<xkb::Keymap>,
    keymap_revision: u64,
    group: u32,
    clipboard: Option<Clipboard>,
    transfers: HashMap<u64, Transfer>,
    exports: HashMap<u64, Export>,
    cursor: Option<(TaskObjectId, (f64, f64))>,
    pointer_object: Option<TaskObjectId>,
    aim_cursor: Option<AimCursor>,
    mouse_route: Option<Route>,
    edit: Option<Edit>,
    requested_editor: Option<(Route, Instant)>,
    overlay: Option<Overlay>,
    redraw: bool,
    badge_active: bool,
    view: ViewSettings,
    controls: ControlsSettings,
    controls_overlay: Option<ControlsOverlay>,
    frame_settings: HashMap<String, FpsSettings>,
    fps: FpsSettings,
    fps_overlay: Option<(FpsSurface, Option<Overlay>)>,
    fps_target: Option<TaskObjectId>,
    fps_value: usize,
    submitted_fps: Option<usize>,
    fps_next: Option<Instant>,
    view_write: Option<ViewWrite>,
    accessibility: Option<(TaskObjectId, Accessible)>,
    saving: Option<Save>,
    next_token: u64,
    counters: Counters,
    changed: u64,
    sequence: u64,
    #[cfg(feature = "starr-probe")]
    clipboard_delay: Option<Instant>,
}

impl Starr {
    pub fn new() -> Self {
        starr_core::i18n::Preference::load().apply();
        let path = profiles::path().ok();
        let legacy = control::profile_path()
            .map_err(|error| error.to_string())
            .and_then(|path| control::load_profile(&path));
        let fallback = legacy
            .as_ref()
            .ok()
            .and_then(|p| p.clone())
            .unwrap_or_default();
        let service = match control::Service::bind() {
            Ok(service) => Some(service),
            Err(error) => {
                eprintln!("Starr: {error}");
                None
            }
        };
        let mut stored_revision = None;
        let loaded = path
            .as_deref()
            .ok_or_else(|| msg::MISSING_PROFILES_DIR.get().to_string())
            .and_then(|path| profiles::load_for(path, starr_core::GAME_PACKAGE))
            .and_then(|stored| match stored {
                Some(store) => {
                    stored_revision = Some(store.revision);
                    Ok(store)
                }
                None => {
                    let profile = legacy.as_ref().map_err(Clone::clone)?;
                    let store = if profile.is_some() {
                        Store::from_legacy(&fallback)?
                    } else {
                        Store::smart()
                    };
                    if profile.is_some() && service.is_some() {
                        profiles::save(path.as_deref().unwrap(), &store, None)?;
                        stored_revision = Some(store.revision);
                    }
                    Ok(store)
                }
            });
        let (store, profile_error) = match loaded {
            Ok(store) => (store, None),
            Err(error) => (Store::from_legacy(&fallback).unwrap(), Some(error)),
        };
        let view = path.as_deref().map_or_else(ViewSettings::default, |path| {
            load_view(path, "ui.json").unwrap_or_else(|error| {
                eprintln!("Starr UI: {error}");
                ViewSettings::default()
            })
        });
        let applications = path
            .as_deref()
            .and_then(|p| {
                Applications::load(p)
                    .map_err(|e| eprintln!("Starr applications: {e}"))
                    .ok()
            })
            .unwrap_or_default();
        let mut frame_settings = HashMap::new();
        if let Some(game) = path.as_deref() {
            for id in applications.list() {
                frame_settings.insert(id.to_owned(), load_fps(game, id));
            }
        }
        let fps = frame_settings.get(PACKAGE).copied().unwrap_or_default();
        let controls = path
            .as_deref()
            .map_or_else(ControlsSettings::default, |path| {
                load_view(path, "controls.json").unwrap_or_else(|error| {
                    eprintln!("Starr controls.json: {error}");
                    ControlsSettings::default()
                })
            });
        let mut mapper = MultiMapper::default();
        mapper.install(store.active(), &mut Vec::new());
        Self {
            service,
            droidloom_version: std::env::var("STARR_DROIDLOOM_VERSION")
                .unwrap_or_else(|_| "unknown".into()),
            session: monotonic_timestamp_nanos().unwrap_or(0),
            legacy: fallback,
            target: PACKAGE.to_owned(),
            applications,
            frame_settings,
            motion: Motion::default(),
            store: Arc::new(store),
            stored_revision,
            canvas: Cell::new(None),
            path,
            profile_error,
            selected: None,
            reason: msg::PAUSED,
            tracker: Default::default(),
            mapper,
            out: Vec::with_capacity(4),
            presented: 0,
            presented_at: 0,
            gadget_reset: None,
            modifier: false,
            ctrl: false,
            shift: false,
            group: 0,
            keymap: None,
            keymap_revision: 0,
            clipboard: None,
            transfers: HashMap::new(),
            exports: HashMap::new(),
            cursor: None,
            pointer_object: None,
            aim_cursor: None,
            mouse_route: None,
            edit: None,
            requested_editor: None,
            overlay: None,
            redraw: true,
            badge_active: false,
            view,
            controls,
            controls_overlay: None,
            fps,
            fps_overlay: None,
            fps_target: None,
            fps_value: 0,
            submitted_fps: None,
            fps_next: None,
            view_write: None,
            accessibility: None,
            saving: None,
            next_token: 0,
            counters: Counters::default(),
            changed: unix_time(),
            sequence: 0,
            #[cfg(feature = "starr-probe")]
            clipboard_delay: None,
        }
    }

    pub fn fd(&self) -> Option<RawFd> {
        self.service.as_ref().map(|s| s.wake.as_raw_fd())
    }

    pub fn deadline(&self, now: Instant) -> Option<Instant> {
        let quick = self
            .mapper
            .deadline()
            .into_iter()
            .chain(self.motion.deadline())
            .min()
            .and_then(|nanos| {
                let clock = monotonic_timestamp_nanos().ok()?;
                Some(now + Duration::from_nanos(nanos.saturating_sub(clock)))
            });
        quick
            .into_iter()
            .chain(
                self.overlay
                    .as_ref()
                    .and_then(|overlay| overlay.deadline(now)),
            )
            .chain(self.gadget_reset.as_ref().map(|reset| {
                if now < reset.earliest {
                    reset.earliest
                } else if self.presented >= reset.frame.saturating_add(2) {
                    now
                } else {
                    reset.deadline
                }
            }))
            .chain(self.fps_next)
            .chain(
                self.controls_overlay
                    .as_ref()
                    .and_then(|controls| controls.overlay.as_ref())
                    .and_then(|overlay| overlay.deadline(now)),
            )
            .chain(
                self.fps_overlay
                    .as_ref()
                    .and_then(|(_, o)| o.as_ref())
                    .and_then(|overlay| overlay.deadline(now)),
            )
            .min()
    }

    pub fn stack_overlay(&mut self, object: TaskObjectId, above: &WlSurface) {
        let mut above = above;
        if let Some(overlay) = self
            .controls_overlay
            .as_mut()
            .and_then(|controls| controls.overlay.as_mut())
            && overlay.object == object
        {
            overlay.stack_above(above);
            above = overlay.surface();
        }
        if let Some(overlay) = self
            .overlay
            .as_mut()
            .filter(|overlay| overlay.object == object)
        {
            overlay.stack_above(above);
            above = overlay.surface();
        }
        if let Some((_, Some(overlay))) = &mut self.fps_overlay
            && overlay.object == object
        {
            overlay.stack_above(above);
        }
    }

    pub fn frame_limit(&self, package: &str) -> Option<u32> {
        self.frame_settings
            .get(package)?
            .limit
            .map(|limit| limit.millihz())
    }

    pub fn tracks_fps(&self, package: &str) -> bool {
        package == self.target
            && (self.fps.enabled
                || self
                    .edit
                    .as_ref()
                    .and_then(|edit| edit.draft.fps)
                    .is_some_and(|fps| fps.enabled))
    }

    fn cancel_editor_interaction(&mut self) {
        if let Some(edit) = &mut self.edit {
            self.redraw |= edit.draft.cancel_interaction();
            edit.pan = None;
        }
    }

    fn label(&self, binding: &Binding) -> String {
        if binding.kind == Kind::Button {
            return match binding.code.as_str() {
                "BTN_RIGHT" => msg::RMB.get().into(),
                "BTN_MIDDLE" => msg::MMB.get().into(),
                code => code.replace("BTN_", ""),
            };
        }
        let Some(key) = binding.physical() else {
            return "—".into();
        };
        if key.0 == 57 {
            return msg::SPACE.get().into();
        }
        if let Some(keymap) = &self.keymap {
            let code = xkb::Keycode::new(starr_core::geometry::evdev_to_xkb(key.0));
            if let Some(symbol) = keymap.key_get_syms_by_level(code, self.group, 0).first() {
                let text = xkb::keysym_to_utf8(*symbol);
                if !text.is_empty() && !text.chars().any(char::is_control) {
                    return text.to_uppercase();
                }
            }
        }
        binding.code.replace("KEY_", "")
    }

    pub fn clipboard_deadline(&self) -> Option<Instant> {
        #[cfg(feature = "starr-probe")]
        {
            self.clipboard_delay
                .filter(|deadline| *deadline > Instant::now())
        }
        #[cfg(not(feature = "starr-probe"))]
        {
            None
        }
    }

    fn status(&mut self, reason: starr_core::i18n::Text) {
        if self.reason != reason {
            self.reason = reason;
            self.bump();
        }
    }

    fn bump(&mut self) {
        self.changed = unix_time();
        self.sequence += 1;
    }
}

pub(super) fn project_root(viewport: &WpViewport, zoom: Zoom, pixels: [u32; 2]) {
    if !zoom.magnified() || pixels.contains(&0) {
        viewport.set_source(-1.0, -1.0, -1.0, -1.0);
        return;
    }
    let crop = zoom.crop();
    let start = std::array::from_fn::<_, 2, _>(|axis| f64::from(pixels[axis]) * crop.origin[axis]);
    let extent = std::array::from_fn::<_, 2, _>(|axis| {
        (f64::from(pixels[axis]) * crop.size[axis]).min(f64::from(pixels[axis]) - start[axis])
    });
    viewport.set_source(start[0], start[1], extent[0], extent[1]);
}

fn unix_time() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn same_task(a: Route, b: Route) -> bool {
    a.object == b.object
        && a.task == b.task
        && a.display == b.display
        && a.incarnation == b.incarnation
        && a.session == b.session
        && a.transport == b.transport
}

impl App {
    fn starr_window(&self, object: TaskObjectId) -> Option<Window> {
        let task = self.tasks.get(&object)?;
        if task.package != self.starr.target || task.closing || task.window.is_none() {
            return None;
        }
        let transport = self.direct_input.starr_generation()?;
        let input::Route {
            task: android_task,
            display,
            incarnation,
        } = task.input_route?;
        let (w, h) = task.logical_size?;
        let (bw, bh) = task.buffer_size;
        let usable = bw > 0
            && bh > 0
            && task.transform == Transform::Normal
            && task.keyboard_logical == 0
            && (task.package != starr_core::GAME_PACKAGE || (bw > bh && task.immersive));
        Some(Window {
            route: Route {
                session: self.starr.session,
                object: object.0,
                task: android_task,
                display,
                incarnation,
                geometry: u64::from(task.configure_serial),
                transport,
            },
            logical: [w, h],
            display: [bw, bh],
            scale: task.applied_scale_120,
            usable,
        })
    }

    fn starr_apply_zoom(&mut self, object: TaskObjectId, zoom: Zoom) -> Result<(), PresenterError> {
        let Some(task) = self.tasks.get_mut(&object) else {
            return Ok(());
        };
        if task.starr_zoom == zoom {
            return Ok(());
        }
        let (Some(root), Some((w, h))) = (task.surface().cloned(), task.logical_size) else {
            return Ok(());
        };
        task.starr_zoom = zoom;
        if let Some(stream) = &task.layers {
            stream.project_editor(zoom, [w, h], &self.compositor)?;
        }
        if task.composed_root
            && let Some(viewport) = &task.viewport
        {
            project_root(viewport, zoom, task.starr_composed_size);
        }
        root.commit();
        Ok(())
    }

    fn starr_drop_editor(&mut self) {
        if let Some(edit) = self.starr.edit.take() {
            self.starr_restore_preview(edit.window);
        }
    }

    fn starr_restore_preview(&mut self, window: Window) {
        if let Err(error) =
            self.starr_apply_zoom(TaskObjectId(window.route.object), Zoom::default())
        {
            eprintln!("Starr preview reset: {error}");
        }
    }

    fn starr_zoom_available(&self, window: Window) -> bool {
        window.usable && self.layer_globals.placement.is_none()
    }

    pub fn starr_draw_controls(&mut self, qh: &QueueHandle<Self>) {
        let target = self
            .starr
            .mapper
            .target()
            .filter(|_| self.starr.controls.enabled && self.starr.edit.is_none());
        let Some((target, window)) = target.and_then(|target| {
            let window = self.starr_window(TaskObjectId(target.route.object))?;
            (window.route == target.route && window.logical[0] >= 320 && window.logical[1] >= 200)
                .then_some((target, window))
        }) else {
            self.starr.controls_overlay = None;
            return;
        };
        let object = TaskObjectId(window.route.object);
        let Some(task) = self
            .tasks
            .get(&object)
            .filter(|task| !task.suspended && task.accepts_present())
        else {
            self.starr.controls_overlay = None;
            return;
        };
        let Some(root) = task.surface() else {
            self.starr.controls_overlay = None;
            return;
        };
        let badge = self.starr.view.show_badge;
        let fps = self.starr.fps.enabled.then(|| {
            let [x, y] = self
                .starr
                .fps
                .corner
                .offset(window.logical, badge, FPS_SIZE);
            Rect([
                f64::from(x),
                f64::from(y),
                f64::from(FPS_SIZE[0]),
                f64::from(FPS_SIZE[1]),
            ])
        });
        let snapshot = ControlsFrame {
            window,
            canvas: target.canvas,
            revision: self.starr.store.revision,
            keymap_revision: self.starr.keymap_revision,
            group: self.starr.group,
            badge,
            fps,
        };
        let old = self.starr.controls_overlay.as_ref();
        if old.is_none_or(|old| old.snapshot != snapshot) {
            if old.is_none_or(|old| old.snapshot.window != window) {
                let above = task
                    .layers
                    .as_ref()
                    .and_then(super::layers::Stream::top_surface)
                    .unwrap_or(root);
                let overlay = Overlay::new(
                    self,
                    qh,
                    object,
                    root,
                    above,
                    window.logical,
                    window.display,
                )
                .map_err(|error| eprintln!("Starr controls: {error}"))
                .ok();
                self.starr.controls_overlay = Some(ControlsOverlay { snapshot, overlay });
            }
            let reserved = badge
                .then_some(editor::BADGE)
                .into_iter()
                .chain(fps)
                .collect();
            let frame = Frame::controls(
                self.starr.store.active(),
                target.canvas,
                (window.display, window.logical),
                reserved,
                |b| self.starr.label(b),
            );
            let controls = self.starr.controls_overlay.as_mut().unwrap();
            controls.snapshot = snapshot;
            if let Some(overlay) = &mut controls.overlay {
                overlay.stage(frame);
            }
        }
        if let Some(controls) = &mut self.starr.controls_overlay
            && let Some(overlay) = &mut controls.overlay
            && let Err(error) = overlay.draw_editor()
        {
            eprintln!("Starr controls: {error}");
            controls.overlay = None;
        }
    }

    pub fn starr_presented(&mut self, object: TaskObjectId, timestamp_ns: u64) {
        if timestamp_ns != 0
            && timestamp_ns != self.starr.presented_at
            && self
                .tasks
                .get(&object)
                .is_some_and(|task| task.package == self.starr.target)
        {
            self.starr.presented_at = timestamp_ns;
            self.starr.presented = self.starr.presented.wrapping_add(1);
        }
        if let Some(task) = self.tasks.get_mut(&object)
            && !task.suspended
            && self.starr.tracks_fps(&task.package)
        {
            task.starr_fps.record(timestamp_ns);
            if self.starr.fps_target == Some(object) && self.starr.fps_next.is_none() {
                self.starr.fps_next = Some(Instant::now() + Duration::from_secs(1));
            }
        }
    }

    pub fn starr_draw_fps(&mut self, qh: &QueueHandle<Self>) {
        let edit = self.starr.edit.as_ref();
        let preview = edit.and_then(|edit| edit.draft.fps);
        let style = preview.unwrap_or(self.starr.fps);
        let window = edit
            .map(|edit| edit.window)
            .or_else(|| self.focused.and_then(|object| self.starr_window(object)))
            .or_else(|| self.starr_single());
        let drawable = window.filter(|w| {
            style.enabled && w.logical[0] >= FPS_SIZE[0] && w.logical[1] >= FPS_SIZE[1]
        });
        let object = drawable.map(|window| TaskObjectId(window.route.object));
        let now = Instant::now();
        if object != self.starr.fps_target || self.starr.fps_next.is_some_and(|next| now >= next) {
            self.starr.fps_target = object;
            (self.starr.fps_value, self.starr.submitted_fps) = object
                .and_then(|object| self.tasks.get_mut(&object))
                .and_then(|task| {
                    let clock = monotonic_timestamp_nanos().ok()?;
                    let submissions = task
                        .layers
                        .is_some()
                        .then(|| task.starr_submitted.sample(clock));
                    Some((task.starr_fps.sample(clock), submissions))
                })
                .unwrap_or_default();
            self.starr.fps_next =
                (self.starr.fps_value > 0).then_some(now + Duration::from_secs(1));
        }
        let Some((window, object)) = drawable
            .zip(object)
            .filter(|_| edit.is_none() || preview.is_some())
        else {
            self.starr.fps_overlay = None;
            return;
        };
        let Some(task) = self
            .tasks
            .get(&object)
            .filter(|task| !task.suspended && task.accepts_present())
        else {
            self.starr.fps_overlay = None;
            return;
        };
        let Some(root) = task.surface() else {
            self.starr.fps_overlay = None;
            return;
        };
        let overlay = self.starr.overlay.as_ref().filter(|o| o.object == object);
        let above = overlay
            .map(Overlay::surface)
            .or_else(|| {
                self.starr
                    .controls_overlay
                    .as_ref()
                    .and_then(|controls| controls.overlay.as_ref())
                    .filter(|overlay| overlay.object == object)
                    .map(Overlay::surface)
            })
            .or_else(|| {
                task.layers
                    .as_ref()
                    .and_then(super::layers::Stream::top_surface)
            })
            .unwrap_or(root);
        let surface = FpsSurface {
            object,
            scale: window.scale,
            offset: style.corner.offset(
                window.logical,
                overlay.is_some() && edit.is_none(),
                FPS_SIZE,
            ),
            font: style.font,
        };
        if self
            .starr
            .fps_overlay
            .as_ref()
            .is_none_or(|(old, _)| *old != surface)
        {
            // Subsurface position and stack order are applied by the parent.
            let created = Overlay::new_fps(
                self,
                qh,
                object,
                root,
                above,
                surface.scale,
                surface.offset,
                surface.font,
            )
            .map_err(|error| eprintln!("Starr FPS: {error}"))
            .ok();
            self.starr.fps_overlay = Some((surface, created));
        }
        if let Some((_, overlay @ Some(_))) = &mut self.starr.fps_overlay {
            let hud = overlay.as_mut().unwrap();
            hud.stage(Frame::fps(
                self.starr.fps_value,
                self.starr.submitted_fps,
                style,
            ));
            if let Err(error) = hud.draw_editor() {
                eprintln!("Starr FPS: {error}");
                *overlay = None;
            }
        }
    }

    fn starr_count(&self) -> usize {
        self.tasks
            .values()
            .filter(|task| {
                task.package == self.starr.target && !task.closing && task.window.is_some()
            })
            .count()
    }

    fn starr_single(&self) -> Option<Window> {
        if self.starr_count() != 1 {
            return None;
        }
        self.tasks
            .keys()
            .find_map(|object| self.starr_window(*object))
    }

    fn starr_canvas(&self, window: Window) -> Option<Target> {
        if !window.usable {
            return None;
        }
        let canvas = match self.starr.canvas.get() {
            Some((display, canvas)) if display == window.display => canvas,
            _ => {
                let canvas = self.starr.store.active().canvas(window.display);
                self.starr.canvas.set(Some((window.display, canvas)));
                canvas
            }
        }?;
        Some(Target {
            route: window.route,
            canvas,
        })
    }

    fn starr_cursor_sample(
        &self,
        object: Option<TaskObjectId>,
        position: (f64, f64),
    ) -> Option<AimCursor> {
        let window = self.starr_window(object?)?;
        Some(AimCursor {
            route: window.route,
            point: window.pixel(position),
        })
    }

    fn starr_aim_point(&self, sample: Option<AimCursor>) -> Option<Point> {
        let target = self.starr.mapper.target()?;
        sample?.at(target)
    }

    pub fn starr_pointer_lost(&mut self) {
        self.starr.cursor = None;
        self.starr.pointer_object = None;
        self.starr.aim_cursor = None;
        self.starr_suspend();
    }

    fn starr_native_touch(&self) -> bool {
        self.pointer_contact.is_some() || self.starr_other_touch()
    }

    fn starr_other_touch(&self) -> bool {
        !self.touch_contacts.is_empty()
            || self
                .clipboard_inputs
                .iter()
                .any(|(_, event, _)| matches!(event, InputEvent::Touch { .. }))
    }

    pub fn starr_forget_mouse(&mut self) {
        self.starr.mouse_route = None;
        self.starr.mapper.end_mouse();
    }

    pub fn starr_send_mouse(
        &mut self,
        contact: PointerContact,
        action: TouchAction,
        time: u64,
    ) -> Result<bool, PresenterError> {
        self.starr_flush_gadget();
        if action == TouchAction::Down
            && let Some(target) = self.starr.mapper.target()
            && target.route.object == contact.object.0
            && !self.starr_native_touch()
        {
            if !self.starr.mapper.begin_mouse() {
                return Ok(false);
            }
            self.starr.mouse_route = Some(target.route);
        }
        let Some(route) = self.starr.mouse_route else {
            return self.send_input(contact.object, contact.event(action), time);
        };
        let Some(window) = self
            .starr_window(contact.object)
            .filter(|window| window.route == route)
        else {
            self.starr_fault();
            return Ok(false);
        };
        let direct_route = input::Route {
            task: route.task,
            display: route.display,
            incarnation: route.incarnation,
        };
        if let Err(error) = self.direct_input.starr_send_scaled(
            direct_route,
            (window.scale, 120),
            monotonic_timestamp_nanos()?.max(time),
            contact.event(action),
        ) {
            eprintln!("Starr mouse input: {error}");
            self.starr_fault();
            return Ok(false);
        }
        if action == TouchAction::Up {
            self.starr_forget_mouse();
        }
        Ok(true)
    }

    fn starr_flush_gadget(&mut self) {
        if let Some(mut reset) = self.starr.gadget_reset.take() {
            if self.starr.mapper.target().map(|t| t.route) != Some(reset.route) {
                // A route change or pause needs only CANCEL on the old route.
                reset.pending.truncate(1);
            }
            if !reset.releases.is_empty() {
                let route = input::Route {
                    task: reset.route.task,
                    display: reset.route.display,
                    incarnation: reset.route.incarnation,
                };
                if self.direct_input.starr_generation() != Some(reset.route.transport) {
                    self.starr.counters.stale += 1;
                    self.starr_fault();
                    return;
                }
                let Ok(timestamp) = monotonic_timestamp_nanos() else {
                    self.starr_fault();
                    return;
                };
                for (role, point) in reset.releases {
                    let result = self.direct_input.starr_send(
                        route,
                        timestamp,
                        InputEvent::Touch {
                            action: TouchAction::Up,
                            pointer_id: role.pointer_id(),
                            x_fixed: fixed_16_16(point[0]),
                            y_fixed: fixed_16_16(point[1]),
                            pressure: 0,
                        },
                    );
                    if let Err(error) = result {
                        eprintln!("Starr input: {error}");
                        self.starr_fault();
                        return;
                    }
                }
            }
            self.starr_send_contacts(&reset.pending);
        }
    }

    fn starr_emit(&mut self) {
        if let Some(reset) = &mut self.starr.gadget_reset {
            // Simultaneous key releases (e.g. S+D+F+Tab) must not flush
            // CANCEL in the same frame as the return. Preserve event order
            // so that the delayed CANCEL cannot retire a subsequent press.
            let same_route = self.starr.mapper.target().map(|t| t.route) == Some(reset.route);
            if !same_route {
                reset.pending.truncate(1);
            }
            let now = Instant::now();
            // A fixed millisecond delay can still put the return and CANCEL
            // into one low-frame-rate game frame, leaving the gadget stuck
            // at the centre. Prefer two presented game frames, with a hard
            // timeout in case presentation feedback is unavailable.
            let frames = self.starr.presented >= reset.frame.saturating_add(2);
            let ready = now >= reset.earliest && (frames || now >= reset.deadline);
            if !ready && (same_route || self.starr.out.is_empty()) {
                reset.pending.append(&mut self.starr.out);
                return;
            }
            self.starr_flush_gadget();
            if let Some(reset) = &mut self.starr.gadget_reset {
                reset.pending.append(&mut self.starr.out);
                return;
            }
        }
        if !self.starr.out.is_empty() {
            let mut out = std::mem::take(&mut self.starr.out);
            self.starr_send_contacts(&out);
            out.clear();
            self.starr.out = out;
        }
    }

    fn starr_send_contacts(&mut self, out: &[Output]) {
        for (index, event) in out.iter().enumerate() {
            // The game samples the thumb once per frame. A MOVE and CANCEL
            // in the same frame can leave it stuck. Never synthesize UP here:
            // releasing a gadget before the return is sampled can fire it.
            if event.contact == Contact::Cancel
                && index > 0
                && matches!(out[index - 1].contact, Contact::Recenter(..))
            {
                let mut releases = Vec::new();
                for previous in out[..index].iter().rev() {
                    let Contact::Recenter(role, point) = previous.contact else {
                        break;
                    };
                    releases.push((role, point));
                }
                releases.reverse();
                let now = Instant::now();
                self.starr.gadget_reset = Some(GadgetReset {
                    route: event.route,
                    releases,
                    pending: out[index..].to_vec(),
                    earliest: now + Duration::from_millis(35),
                    deadline: now + Duration::from_millis(180),
                    frame: self.starr.presented,
                });
                break;
            }
            let route = input::Route {
                task: event.route.task,
                display: event.route.display,
                incarnation: event.route.incarnation,
            };
            let current = self.starr_window(TaskObjectId(event.route.object));
            if self.direct_input.starr_generation() != Some(event.route.transport) {
                self.starr.counters.stale += 1;
                self.starr_fault();
                break;
            }
            if !matches!(event.contact, Contact::Cancel | Contact::Recenter(..))
                && (current.map(|w| w.route) != Some(event.route)
                    || self.focused != Some(TaskObjectId(event.route.object))
                    || self
                        .tasks
                        .get(&TaskObjectId(event.route.object))
                        .is_none_or(|task| task.suspended)
                    || self.text_input.starr_editor(event.route.task)
                    || self
                        .starr
                        .selected
                        .is_none_or(|selected| !same_task(selected, event.route)))
            {
                self.starr.counters.stale += 1;
                self.starr_fault();
                break;
            }
            let Ok(timestamp) = monotonic_timestamp_nanos() else {
                self.starr_fault();
                break;
            };
            let result = match event.contact {
                Contact::Cancel => {
                    self.starr.counters.resets += 1;
                    let cancelled = self.direct_input.starr_cancel(route, timestamp);
                    if self.starr.mouse_route != Some(event.route) {
                        cancelled
                    } else if self.starr.mapper.mouse_active()
                        && let Some(mouse) = self.pointer_contact
                        && let Some(window) = current.filter(|w| w.route == event.route)
                    {
                        // Cancelling an aim also cancelled the still-held native click.
                        // Rejoin the same route only, never on pause or focus loss.
                        cancelled.and_then(|()| {
                            self.direct_input.starr_send_scaled(
                                route,
                                (window.scale, 120),
                                timestamp,
                                mouse.event(TouchAction::Down),
                            )
                        })
                    } else {
                        self.pointer_contact = None;
                        self.starr_forget_mouse();
                        cancelled
                    }
                }
                contact => {
                    let (action, role, point) = match contact {
                        Contact::Down(role, point) => (TouchAction::Down, role, point),
                        Contact::Move(role, point) | Contact::Recenter(role, point) => {
                            (TouchAction::Motion, role, point)
                        }
                        Contact::Up(role, point) => (TouchAction::Up, role, point),
                        Contact::Cancel => unreachable!(),
                    };
                    let pointer_id = role.pointer_id();
                    self.direct_input.starr_send(
                        route,
                        timestamp,
                        InputEvent::Touch {
                            action,
                            pointer_id,
                            x_fixed: fixed_16_16(point[0]),
                            y_fixed: fixed_16_16(point[1]),
                            pressure: if action == TouchAction::Up {
                                0
                            } else {
                                u16::MAX
                            },
                        },
                    )
                }
            };
            if let Err(error) = result {
                eprintln!("Starr input: {error}");
                self.starr_fault();
                break;
            }
        }
    }

    fn starr_fault(&mut self) {
        self.starr.gadget_reset = None;
        self.direct_input.disconnect();
        self.clear_contacts();
        self.starr.counters.transport_failures += 1;
        self.starr.motion = Motion::default();
        self.starr.mapper.set_target(None, &mut self.starr.out);
        self.starr.out.clear(); // The original socket closed. Android owns retirement.
        self.starr.selected = None;
        self.starr.status(msg::INPUT_LOST);
    }

    fn starr_pause(&mut self, reason: starr_core::i18n::Text) {
        self.starr.motion = Motion::default();
        self.starr.mapper.recenter_tap_aims(&mut self.starr.out);
        self.starr.mapper.set_target(None, &mut self.starr.out);
        self.starr_emit();
        self.starr.selected = None;
        self.starr.status(reason);
    }

    pub fn starr_suspend(&mut self) {
        self.starr.cancel_editor_interaction();
        self.starr.motion = Motion::default();
        self.starr.mapper.recenter_tap_aims(&mut self.starr.out);
        self.starr.mapper.set_target(None, &mut self.starr.out);
        self.starr_emit();
    }

    fn starr_switch(&mut self, package: &str) {
        if package == self.starr.target {
            return;
        }
        // Retire contacts on the old route before changing the session, even
        // when two apps share the same Android display.
        self.starr_pause(msg::PAUSED);
        self.starr.session = self.starr.session.wrapping_add(1).max(1);
        self.starr.requested_editor = None;
        self.starr.clipboard = None;
        self.starr.transfers.clear();
        self.starr.overlay = None;
        self.starr.controls_overlay = None;
        self.starr.fps_overlay = None;
        self.starr.fps_target = None;
        self.starr.accessibility = None;
        self.starr.tracker = Default::default();
        self.starr.canvas.set(None);
        self.starr.target = package.to_owned();
        self.starr.fps = self
            .starr
            .frame_settings
            .get(package)
            .copied()
            .unwrap_or_default();
        self.starr.path = profiles::path()
            .ok()
            .and_then(|base| starr_core::apps::layout_path(&base, package).ok());
        let loaded = self
            .starr
            .path
            .as_deref()
            .ok_or_else(|| msg::NO_PROFILES_DIR.get().to_owned())
            .and_then(|path| profiles::load_for(path, package));
        let store = match loaded {
            Ok(Some(store)) => {
                self.starr.profile_error = None;
                self.starr.stored_revision = Some(store.revision);
                store
            }
            result => {
                self.starr.profile_error = result.err();
                self.starr.stored_revision = None;
                if package == starr_core::GAME_PACKAGE {
                    Store::smart()
                } else {
                    Store::application(package)
                }
            }
        };
        self.starr
            .mapper
            .install(store.active(), &mut self.starr.out);
        self.starr.store = Arc::new(store);
        self.starr.aim_cursor = self
            .starr
            .cursor
            .and_then(|(o, p)| self.starr_cursor_sample(Some(o), p));
        self.starr.redraw = true;
        self.starr.bump();
    }

    fn starr_can_switch(&self) -> bool {
        self.starr.edit.is_none()
            && self.starr.saving.is_none()
            && self.starr.view_write.is_none()
            && self.starr.exports.is_empty()
    }

    fn starr_application(&mut self, action: AppAction, package: &str) -> Result<(), Failure> {
        if cfg!(feature = "starr-probe") {
            return Err(control::failure("target", msg::INVALID_APP.get()));
        }
        if !self.starr_can_switch() {
            return Err(control::failure("busy", msg::APP_BUSY.get()));
        }
        let game = profiles::path().map_err(|e| control::failure("io", e.to_string()))?;
        self.starr
            .applications
            .change(&game, package, action)
            .map_err(|e| control::failure("application", e))?;
        match action {
            AppAction::Add => {
                self.starr
                    .frame_settings
                    .insert(package.to_owned(), load_fps(&game, package));
            }
            AppAction::Remove => {
                self.starr.frame_settings.remove(package);
            }
            AppAction::Select => {}
        }
        if action != AppAction::Remove {
            self.starr_switch(package);
        } else if self.starr.target == package {
            self.starr_switch(starr_core::GAME_PACKAGE);
        }
        self.starr.bump();
        self.update_output_refreshes()
            .map_err(|error| control::failure("display", error.to_string()))
    }

    fn starr_sync(&mut self) {
        if !cfg!(feature = "starr-probe")
            && self.starr_can_switch()
            && let Some(task) = self.focused.and_then(|o| self.tasks.get(&o))
            && !task.closing
            && task.package != self.starr.target
            && self.starr.applications.contains(&task.package)
        {
            let selected = task.package.clone();
            self.starr_switch(&selected);
        }
        // Only a new installation follows the initial display. A saved
        // selection (including a custom profile) always takes precedence.
        if self.starr.target == PACKAGE
            && self.starr.stored_revision.is_none()
            && self.starr.profile_error.is_none()
            && self.starr.edit.is_none()
            && self.starr.selected.is_none()
            && self.starr.saving.is_none()
            && let Some(window) = self.starr_single()
            && let Some(preset) = profiles::Preset::for_display(window.display)
            && self.starr.store.active_profile != preset.id()
        {
            Arc::make_mut(&mut self.starr.store).active_profile = preset.id().to_owned();
            self.starr.canvas.set(None);
            self.starr
                .mapper
                .install(self.starr.store.active(), &mut self.starr.out);
            self.starr.bump();
        }
        if let Some((route, deadline)) = self.starr.requested_editor {
            if Instant::now() >= deadline {
                self.starr.requested_editor = None;
            } else if self.focused == Some(TaskObjectId(route.object)) {
                self.starr.requested_editor = None;
                if let Some(window) = self
                    .starr_window(TaskObjectId(route.object))
                    .filter(|window| same_task(window.route, route))
                {
                    let _ = self.starr_open(window);
                }
            }
        }
        if let Some(old) = self.starr.edit.as_ref().map(|edit| edit.window) {
            let object = TaskObjectId(old.route.object);
            match self
                .starr_window(object)
                .filter(|window| same_task(window.route, old.route))
            {
                None => {
                    self.starr_drop_editor();
                    self.starr.status(msg::EDITOR_CHANGED);
                }
                Some(window) if window != old => {
                    let edit = self.starr.edit.as_mut().unwrap();
                    edit.draft.cancel_interaction();
                    edit.window = window;
                    edit.zoom = Zoom::default();
                    edit.pan = None;
                    self.starr.redraw = true;
                    if !window.usable || edit.draft.active().canvas(window.display).is_none() {
                        edit.draft.message = msg::BOUNDS_CHANGED.get().into();
                    }
                }
                _ => {}
            }
        }
        let Some(selected) = self.starr.selected else {
            return;
        };
        let Some(window) = self
            .starr_window(TaskObjectId(selected.object))
            .filter(|window| same_task(window.route, selected))
        else {
            // Minimization is also a pause, even if the compositor retains the surface.
            self.starr_pause(msg::ROUTE_CHANGED);
            return;
        };
        if window.route.geometry != selected.geometry {
            self.starr_pause(msg::CANVAS_CHANGED);
            return;
        }
        if self.text_input.starr_editor(selected.task) {
            self.starr_pause(msg::TEXT_INPUT);
            return;
        }
        let Some(target) = self.starr_canvas(window) else {
            self.starr_pause(msg::CHECK_GEOMETRY);
            return;
        };
        let focused = self.focused == Some(TaskObjectId(selected.object))
            && self
                .tasks
                .get(&TaskObjectId(selected.object))
                .is_some_and(|task| !task.suspended);
        if self.starr.mapper.target() != focused.then_some(target) {
            self.starr.motion = Motion::default();
        }
        self.starr
            .mapper
            .set_target(focused.then_some(target), &mut self.starr.out);
        self.starr_emit();
        if self.starr.selected.is_some() {
            self.starr.status(if focused {
                msg::CONTROLS_ON
            } else {
                msg::INPUT_PAUSED
            });
        }
    }

    pub fn starr_enter(&mut self, raw: &[u32]) {
        self.starr.mapper.keyboard_enter(
            raw.iter()
                .filter_map(|&code| u16::try_from(code).ok().map(Physical)),
        );
    }

    pub fn starr_modifiers(&mut self, ctrl: bool, alt: bool, shift: bool, logo: bool, group: u32) {
        self.starr.modifier = ctrl || alt || shift || logo;
        self.starr.ctrl = ctrl && !alt && !logo;
        self.starr.shift = shift;
        self.starr.redraw |= self.starr.group != group;
        self.starr.group = group;
    }

    pub fn starr_keymap(&mut self, source: String) {
        self.starr.redraw = true;
        self.starr.keymap_revision = self.starr.keymap_revision.wrapping_add(1);
        self.starr.keymap = xkb::Keymap::new_from_string(
            &xkb::Context::new(xkb::CONTEXT_NO_FLAGS),
            source,
            xkb::KEYMAP_FORMAT_TEXT_V1,
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        );
    }

    fn starr_enable(&mut self, window: Window) -> Result<(), Failure> {
        if self.starr.service.is_none()
            || self.starr.edit.is_some()
            || self.starr.saving.is_some()
            || self.starr.profile_error.is_some()
            || self.text_input.starr_editor(window.route.task)
            || self.starr_canvas(window).is_none()
        {
            return Err(control::failure("geometry", msg::RETURN_AFTER_CHECK.get()));
        }
        self.starr.selected = Some(window.route);
        self.starr_sync();
        Ok(())
    }

    pub fn starr_key(&mut self, event: &super::KeyEvent, edge: Edge) -> bool {
        let Ok(raw) = u16::try_from(event.raw_code) else {
            return false;
        };
        self.starr_sync();
        if Physical(raw) == EDITOR_KEY
            && edge == Edge::Press
            && self.starr.ctrl
            && self.starr.shift
            && let Some(window) = self.focused.and_then(|object| self.starr_window(object))
            && self.starr.mapper.claim(EDITOR_KEY, edge)
        {
            if self.starr_editing(self.focused) {
                self.starr_editor_key(Physical(1), None);
            } else if let Err(error) = self.starr_open(window) {
                eprintln!("Starr editor: {}", error.message);
            }
            return true;
        }
        if self.starr_editing(self.focused) {
            let key = Physical(raw);
            if edge == Edge::Press && self.starr.mapper.claim(key, edge) {
                self.starr_editor_key(key, event.utf8.as_deref());
                return true;
            }
            if edge == Edge::Repeat && !self.starr.mapper.seen(key) {
                return true;
            }
            return self.starr_button(key, edge, self.starr.aim_cursor);
        }
        if Physical(raw) == F8 {
            let window = self.focused.and_then(|object| self.starr_window(object));
            let (consume, toggle) =
                self.starr
                    .mapper
                    .toggle_press(edge, window.is_some(), self.starr.modifier);
            if toggle && let Some(window) = window {
                if self
                    .starr
                    .selected
                    .is_some_and(|route| same_task(route, window.route))
                {
                    self.starr_pause(msg::PAUSED);
                } else {
                    self.starr_pause(msg::PAUSED);
                    if self.starr_enable(window).is_err() {
                        self.starr.status(msg::CHECK_PROFILE);
                    }
                }
            }
            return consume;
        }
        self.starr_button(Physical(raw), edge, self.starr.aim_cursor)
    }

    fn starr_button(&mut self, key: Physical, edge: Edge, sample: Option<AimCursor>) -> bool {
        let native = self.starr_other_touch()
            || (self.pointer_contact.is_some() && self.starr.mouse_route.is_none());
        let now = monotonic_timestamp_nanos().unwrap_or(0);
        // The edge samples the actual pointer, superseding queued motion.
        self.starr.motion = Motion::default();
        let cursor = self.starr_aim_point(sample);
        let player = self.starr_player(true);
        self.starr
            .mapper
            .sample(cursor.filter(|_| !native), player, &mut self.starr.out);
        let consume = self.starr.mapper.button(
            key,
            edge,
            now,
            self.starr.modifier,
            native,
            &mut self.starr.out,
        );
        self.starr_emit();
        consume
    }

    fn starr_open(&mut self, window: Window) -> Result<(), Failure> {
        if self.focused != Some(TaskObjectId(window.route.object)) {
            return Err(control::failure("focus", msg::FOCUS_STARR.get()));
        }
        if self.starr.service.is_none()
            || self.starr.saving.is_some()
            || self.starr.edit.is_some()
            || self.starr.view_write.is_some()
            || self.starr_native_touch()
        {
            return Err(control::failure("editor", msg::FINISH_INPUT.get()));
        }
        self.starr_pause(msg::EDITING);
        self.starr.next_token += 1;
        let mut draft = Draft::new(&self.starr.store);
        if let Some(error) = &self.starr.profile_error {
            draft.message = localized!("Ошибка профиля · {error}", "Profile error · {error}");
        } else if !window.usable {
            draft.message = if self.starr.target == PACKAGE {
                msg::WAIT_LANDSCAPE
            } else {
                msg::APP_CANVAS
            }
            .get()
            .into();
        }
        self.starr.redraw = true;
        self.starr.edit = Some(Edit {
            window,
            id: self.starr.next_token,
            draft,
            zoom: Zoom::default(),
            pan: None,
            wheel: 0.0,
        });
        self.update_text_input();
        self.starr.bump();
        Ok(())
    }

    pub fn starr_editing(&self, object: Option<TaskObjectId>) -> bool {
        object.is_some()
            && self
                .starr
                .edit
                .as_ref()
                .is_some_and(|e| object == Some(TaskObjectId(e.window.route.object)))
    }

    pub fn starr_text(&self) -> Option<(u64, u8, String)> {
        if self.focused != self.text_input.entered || !self.starr_editing(self.focused) {
            return None;
        }
        let edit = self.starr.edit.as_ref()?;
        let text = edit.draft.text.as_ref()?;
        Some((edit.id, text.field as u8, text.value.clone()))
    }

    pub fn starr_ime(
        &mut self,
        id: u64,
        field: u8,
        surrounding: &str,
        before: u32,
        commit: Option<&str>,
        preedit: Option<&str>,
    ) {
        if !self.starr_editing(self.focused) {
            return;
        }
        let Some(edit) = self.starr.edit.as_mut().filter(|e| e.id == id) else {
            return;
        };
        let Some(text) = edit.draft.text.as_mut().filter(|t| t.field as u8 == field) else {
            return;
        };
        if text.value != surrounding {
            return;
        }
        let retained = text.value.len().saturating_sub(before as usize);
        if !text.value.is_char_boundary(retained) {
            return;
        }
        text.value.truncate(retained);
        self.starr.redraw = true;
        if let Some(preedit) = preedit {
            text.preedit = preedit
                .chars()
                .filter(|c| !c.is_control())
                .take(96)
                .collect();
        }
        if let Some(commit) = commit {
            edit.draft.edit_text(Some(commit), false);
        }
    }

    fn starr_close(&mut self) {
        self.starr_drop_editor();
        self.update_text_input();
        self.starr_pause(msg::PAUSED);
        self.starr.bump();
    }

    fn starr_write_view(
        &mut self,
        change: ViewChange,
        reply: Option<(u64, SyncSender<Reply>)>,
    ) -> Result<(), String> {
        if self.starr.view_write.is_some() {
            return Err(msg::UI_BUSY.get().into());
        }
        let name = match change {
            ViewChange::Badge(_) => "ui.json",
            ViewChange::Fps(_) => "fps.json",
            ViewChange::Controls(_) => "controls.json",
        };
        let path = if matches!(change, ViewChange::Fps(_)) {
            self.starr.path.clone().ok_or(msg::NO_SETTINGS_DIR.get())?
        } else {
            profiles::path().map_err(|_| msg::NO_SETTINGS_DIR.get())?
        }
        .with_file_name(name);
        let wake = self
            .starr
            .service
            .as_ref()
            .ok_or(msg::NO_SOCKET.get())?
            .notify
            .try_clone()
            .map_err(|error| error.to_string())?;
        let (done, result) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("starr-view".into())
            .spawn(move || {
                let saved = match change {
                    ViewChange::Badge(view) => serde_json::to_vec(&view),
                    ViewChange::Fps(fps) => serde_json::to_vec(&fps),
                    ViewChange::Controls(controls) => serde_json::to_vec(&controls),
                }
                .map_err(|error| error.to_string())
                .and_then(|bytes| profiles::write_atomic(&path, &bytes));
                let _ = done.send(saved);
                let _ = wake.send(&[1]);
            })
            .map_err(|error| error.to_string())?;
        self.starr.view_write = Some(ViewWrite {
            change,
            result,
            reply,
        });
        Ok(())
    }

    fn starr_editor_command(&mut self, command: editor::Command, use_cursor: bool) {
        if self.starr.saving.is_some() || !self.starr_editing(self.focused) {
            return;
        }
        let zoom_available = self
            .starr
            .edit
            .as_ref()
            .is_some_and(|edit| self.starr_zoom_available(edit.window));
        let Some(edit) = &mut self.starr.edit else {
            return;
        };
        let window = edit.window;
        let draft = &mut edit.draft;
        if draft.dragging()
            || edit.pan.is_some()
            || (draft.fps.is_some()
                && (self.starr.view_write.is_some() || !matches!(command, editor::Command::Fps(_))))
            || (draft.save_warning.is_some()
                && !matches!(
                    command,
                    editor::Command::SaveAnyway
                        | editor::Command::ReviewSave
                        | editor::Command::Back
                ))
        {
            return;
        }
        self.starr.redraw = true;
        match command {
            editor::Command::Fps(FpsCommand::Open) if draft.can_zoom() => {
                draft.fps = Some(self.starr.fps);
                draft.message.clear();
                draft.focus = 0;
            }
            editor::Command::Fps(FpsCommand::Save) if draft.fps.is_some() => {
                if draft.text.is_some() {
                    draft.commit_text();
                    if draft.text.is_some() {
                        return;
                    }
                }
                let change = ViewChange::Fps(draft.fps.unwrap());
                if let Err(error) = self.starr_write_view(change, None) {
                    self.starr.edit.as_mut().unwrap().draft.message = error;
                }
            }
            editor::Command::Fps(command) => draft.fps_command(command),
            editor::Command::ZoomStep(steps) if zoom_available && draft.can_zoom() => {
                let half = window.logical.map(|n| f64::from(n) / 2.0);
                let pointer = self
                    .starr
                    .cursor
                    .filter(|(object, _)| Some(*object) == self.focused && use_cursor)
                    .map(|(_, (x, y))| [x, y])
                    .filter(|point| {
                        self.starr
                            .overlay
                            .as_ref()
                            .and_then(|o| o.frame.as_ref())
                            .is_none_or(|frame| {
                                !frame.over_panel(*point) && frame.button_at(*point).is_none()
                            })
                    });
                edit.zoom = edit
                    .zoom
                    .change(steps, pointer.unwrap_or(half), window.logical);
            }
            editor::Command::ResetZoom if draft.can_zoom() => edit.zoom = Zoom::default(),
            editor::Command::ZoomStep(_) | editor::Command::ResetZoom => {}

            editor::Command::ToggleBadge => {
                let change = ViewChange::Badge(ViewSettings {
                    show_badge: !self.starr.view.show_badge,
                });
                if let Err(error) = self.starr_write_view(change, None) {
                    self.starr.edit.as_mut().unwrap().draft.message = error;
                }
            }
            editor::Command::ToggleControls => {
                let change = ViewChange::Controls(ControlsSettings {
                    enabled: !self.starr.controls.enabled,
                });
                if let Err(error) = self.starr_write_view(change, None) {
                    self.starr.edit.as_mut().unwrap().draft.message = error;
                }
            }
            editor::Command::Reload if draft.confirm_reload => {
                *draft = Draft::new(&self.starr.store);
                draft.message = msg::RELOADED.get().into();
                self.starr.status(msg::EDITING);
            }
            editor::Command::Reload if draft.can_reload => draft.confirm_reload = true,
            editor::Command::Close if !draft.confirm_close && draft.dirty() => {
                draft.confirm_close = true
            }
            editor::Command::Close => self.starr_close(),
            editor::Command::Save | editor::Command::SaveAnyway => {
                if command == editor::Command::Save && !draft.confirm_save(window.display) {
                    return;
                }
                if command == editor::Command::SaveAnyway && draft.save_warning.take().is_none() {
                    return;
                }
                let result = if !window.usable {
                    Err(control::failure("geometry", msg::WAIT_CANVAS.get()))
                } else {
                    self.starr_save(draft_store(&self.starr), None)
                };
                if let Err(error) = result
                    && let Some(edit) = &mut self.starr.edit
                {
                    edit.draft.message = error.message;
                }
            }
            command => {
                if matches!(command, editor::Command::Scroll(_)) {
                    if let Some(frame) = self.starr.overlay.as_ref().and_then(|o| o.frame.as_ref())
                    {
                        draft.limit_scroll(frame.scroll_max);
                    }
                }
                let point = self
                    .starr
                    .cursor
                    .filter(|(object, _)| Some(*object) == self.focused && use_cursor)
                    .map(|(_, (x, y))| [x, y])
                    .filter(|p| {
                        self.starr
                            .overlay
                            .as_ref()
                            .and_then(|o| o.frame.as_ref())
                            .is_none_or(|f| !f.over_panel(*p))
                    })
                    .and_then(|p| {
                        let zoom = self
                            .tasks
                            .get(&TaskObjectId(window.route.object))
                            .map_or(Zoom::default(), |task| task.starr_zoom);
                        draft
                            .canvas(window.logical)
                            .normalize(zoom.task_point(p, window.logical))
                    });
                let pasting = command == editor::Command::Paste;
                let before = draft.active().elements.len();
                draft.command(
                    command,
                    &mut self.starr.clipboard,
                    point,
                    window.display,
                    self.starr.shift,
                );
                if draft.measuring_canvas() {
                    edit.zoom = Zoom::default();
                }
                if pasting {
                    self.starr.counters.pasted +=
                        draft.active().elements.len().saturating_sub(before) as u64;
                }
            }
        }
    }

    fn starr_editor_key(&mut self, key: Physical, text: Option<&str>) {
        if self.starr.saving.is_some() {
            return;
        }
        self.starr.redraw = true;
        let edit = self.starr.edit.as_mut().unwrap();
        let draft = &mut edit.draft;
        if draft.fps.is_some() && self.starr.view_write.is_some() {
            return;
        }
        let frame = self
            .starr
            .overlay
            .as_ref()
            .and_then(|o| o.frame.as_ref())
            .filter(|f| f.editing);
        if key.0 == 1 {
            if edit.pan.take().is_some() {
                return;
            }
            if draft.save_warning.take().is_some() {
                draft.focus = 0;
            } else if draft.confirm_close || draft.confirm_reload {
                draft.confirm_close = false;
                draft.confirm_reload = false;
            } else if !draft.cancel_interaction() {
                if draft.fps.is_some() {
                    draft.fps_command(FpsCommand::Cancel);
                    return;
                }
                self.starr_editor_command(editor::Command::Close, false);
            }
            return;
        }
        if draft.dragging() {
            return;
        }
        if draft.text.is_some() {
            match key.0 {
                28 | 96 => draft.commit_text(),
                14 => draft.edit_text(None, true),
                30 if self.starr.ctrl => draft.clear_text(),
                _ if !self.starr.ctrl => draft.edit_text(text, false),
                _ => {}
            }
            return;
        }
        if key.0 == 15 {
            if let Some(frame) = frame
                && !frame.buttons.is_empty()
            {
                let len = frame.buttons.len();
                let next = if draft.focus == 0 {
                    if self.starr.shift { len - 1 } else { 0 }
                } else {
                    (draft.focus - 1 + if self.starr.shift { len - 1 } else { 1 }) % len
                };
                draft.focus = next + 1;
            }
            return;
        }
        if let Some(frame) = frame
            && key.0 == 28
            && draft.focus > 0
            && let Some(button) = frame.buttons.get(draft.focus - 1)
        {
            self.starr_editor_command(button.command.clone(), false);
            return;
        }
        if draft.capture.is_some() {
            let conflict = draft.has_conflict();
            draft.binding(key, Kind::Key, self.starr.modifier);
            if !conflict && draft.has_conflict() {
                self.starr.counters.binding_conflicts += 1;
            }
            return;
        }
        if draft.confirm_close || draft.confirm_reload || draft.save_warning.is_some() {
            return;
        }
        let command = match (self.starr.ctrl, key.0) {
            (true, 46) => editor::Command::Copy,
            (true, 47) => editor::Command::Paste,
            (true, 44) => editor::Command::Undo,
            (true, 31) => editor::Command::Save,
            (true, 13 | 78) => editor::Command::ZoomStep(1),
            (true, 12 | 74) => editor::Command::ZoomStep(-1),
            (true, 11 | 82) => editor::Command::ResetZoom,
            (false, 111) => editor::Command::Remove,
            (false, 104) => editor::Command::Scroll(-8),
            (false, 109) => editor::Command::Scroll(8),
            _ => return,
        };
        self.starr_editor_command(command, true);
    }

    pub fn starr_pointer(
        &mut self,
        object: Option<TaskObjectId>,
        event: &super::PointerEvent,
    ) -> bool {
        use super::PointerEventKind;
        self.starr_sync();
        let sample = self.starr_cursor_sample(object, event.position);
        match event.kind {
            PointerEventKind::Leave { .. } => self.starr.cursor = None,
            PointerEventKind::Enter { .. }
            | PointerEventKind::Motion { .. }
            | PointerEventKind::Press { .. }
            | PointerEventKind::Release { .. } => {
                self.starr.cursor = object.map(|object| (object, event.position));
            }
            _ => {}
        }
        let point = [event.position.0, event.position.1];
        if self.starr_editing(object) {
            let window = self.starr.edit.as_ref().unwrap().window;
            let zoom = object
                .and_then(|o| self.tasks.get(&o))
                .map_or(Zoom::default(), |task| task.starr_zoom);
            let task_point = zoom.task_point(point, window.logical);
            let active = self.starr.saving.is_none() && self.focused == object;
            match event.kind {
                PointerEventKind::Press { button, .. } => {
                    let Ok(code) = u16::try_from(button) else {
                        return true;
                    };
                    let key = Physical(code);
                    if !self.starr.mapper.claim(key, Edge::Press) {
                        return self.starr_button(key, Edge::Press, sample);
                    }
                    if !active {
                        return true;
                    }
                    self.starr.redraw = true;
                    let draft = &mut self.starr.edit.as_mut().unwrap().draft;
                    let frame = self
                        .starr
                        .overlay
                        .as_ref()
                        .and_then(|o| o.frame.as_ref())
                        .filter(|f| f.editing);
                    if key == LEFT {
                        if let Some((i, command)) = frame.and_then(|f| f.button_at(point)) {
                            draft.focus = i + 1;
                            let use_cursor = !matches!(command, editor::Command::ZoomStep(_));
                            self.starr_editor_command(command, use_cursor);
                        } else if frame.is_some_and(|f| !f.over_panel(point)) {
                            let edit = self.starr.edit.as_mut().unwrap();
                            if edit.window.usable {
                                edit.draft.press_canvas(
                                    task_point,
                                    edit.window.logical,
                                    edit.window.display,
                                    self.starr.shift,
                                );
                            }
                        }
                    } else if key == MIDDLE
                        && zoom.magnified()
                        && draft.can_zoom()
                        && frame
                            .is_some_and(|f| !f.over_panel(point) && f.button_at(point).is_none())
                    {
                        let edit = self.starr.edit.as_mut().unwrap();
                        edit.pan = Some((point, zoom));
                    } else {
                        let conflict = draft.has_conflict();
                        draft.binding(key, Kind::Button, self.starr.modifier);
                        if !conflict && draft.has_conflict() {
                            self.starr.counters.binding_conflicts += 1;
                        }
                    }
                }
                PointerEventKind::Release { button, .. } => {
                    if button == u32::from(LEFT.0) {
                        let edit = self.starr.edit.as_mut().unwrap();
                        self.starr.redraw |= edit.draft.dragging();
                        edit.draft.drag(task_point, edit.window.logical, true);
                    }
                    if button == u32::from(MIDDLE.0) {
                        self.starr.edit.as_mut().unwrap().pan = None;
                    }
                    if let Ok(code) = u16::try_from(button) {
                        return self.starr_button(Physical(code), Edge::Release, sample);
                    }
                }
                PointerEventKind::Motion { .. } if active => {
                    let edit = self.starr.edit.as_mut().unwrap();
                    if let Some((start, zoom)) = edit.pan {
                        edit.zoom = zoom.pan(
                            [point[0] - start[0], point[1] - start[1]],
                            edit.window.logical,
                        );
                        self.starr.redraw = true;
                    } else {
                        self.starr.redraw |= edit.draft.dragging();
                        edit.draft.drag(task_point, edit.window.logical, false);
                    }
                }
                PointerEventKind::Leave { .. } => self.starr.cancel_editor_interaction(),
                PointerEventKind::Axis { vertical, .. } if active && self.starr.ctrl => {
                    if self
                        .starr
                        .overlay
                        .as_ref()
                        .and_then(|o| o.frame.as_ref())
                        .is_some_and(|f| !f.over_panel(point) && f.button_at(point).is_none())
                    {
                        let amount = if vertical.value120 != 0 {
                            f64::from(vertical.value120) / 120.0
                        } else if vertical.discrete != 0 {
                            f64::from(vertical.discrete)
                        } else {
                            vertical.absolute / 48.0
                        };
                        let edit = self.starr.edit.as_mut().unwrap();
                        let sum = edit.wheel - amount;
                        let steps = sum.trunc().clamp(-3.0, 3.0) as i32;
                        edit.wheel = sum.fract();
                        if steps != 0 {
                            self.starr_editor_command(editor::Command::ZoomStep(steps), true);
                        }
                    }
                }
                PointerEventKind::Axis { vertical, .. } if active && vertical.absolute != 0.0 => {
                    self.starr_editor_command(
                        editor::Command::Scroll(if vertical.absolute > 0.0 { 1 } else { -1 }),
                        false,
                    );
                }
                _ => {}
            }
            return true;
        }
        match event.kind {
            PointerEventKind::Press { button, .. } | PointerEventKind::Release { button, .. } => {
                let Ok(button) = u16::try_from(button) else {
                    return false;
                };
                let edge = if matches!(event.kind, PointerEventKind::Press { .. }) {
                    Edge::Press
                } else {
                    Edge::Release
                };
                let key = Physical(button);
                if edge == Edge::Press
                    && key == LEFT
                    && self.starr.view.show_badge
                    && editor::BADGE.contains(point)
                    && self.starr.overlay.as_ref().is_some_and(|o| {
                        Some(o.object) == object && o.frame.as_ref().is_some_and(|f| !f.editing)
                    })
                    && let Some(window) = object.and_then(|object| self.starr_window(object))
                    && !self.starr_native_touch()
                    && self.starr.mapper.consume_click()
                {
                    if self.focused == object {
                        if let Err(error) = self.starr_open(window) {
                            eprintln!("Starr: {}", error.message);
                        }
                    } else {
                        self.starr.requested_editor =
                            Some((window.route, Instant::now() + Duration::from_millis(300)));
                    }
                    return true;
                }
                if edge == Edge::Press && object != self.focused {
                    if key == LEFT && object.is_some() {
                        self.starr_suspend();
                    }
                    return false;
                }
                let stock_release =
                    key == LEFT && edge == Edge::Release && self.pointer_contact.is_some();
                self.starr_button(key, edge, sample) && !stock_release
            }
            PointerEventKind::Enter { .. }
            | PointerEventKind::Motion { .. }
            | PointerEventKind::Leave { .. } => {
                let cursor = if matches!(event.kind, PointerEventKind::Leave { .. }) {
                    None
                } else {
                    self.starr_aim_point(sample)
                };
                if matches!(event.kind, PointerEventKind::Motion { .. })
                    && let Some(p) = cursor
                    && self.starr.mapper.can_coalesce_motion(p)
                    && let Ok(now) = monotonic_timestamp_nanos()
                {
                    let crossing = self.starr.mapper.crossing_center(p);
                    if self.starr.motion.push(p, now, crossing) {
                        self.starr.counters.move_coalesced += 1;
                    }
                } else {
                    self.starr.motion = Motion::default();
                    self.starr.mapper.cursor(cursor, &mut self.starr.out);
                    self.starr_emit();
                }
                false
            }
            _ => false,
        }
    }

    pub fn starr_draw(&mut self, qh: &QueueHandle<Self>) {
        let editing = self.starr.edit.as_ref().map(|e| e.window);
        if editing.is_none() && !self.starr.view.show_badge {
            self.starr.overlay = None;
            self.starr.accessibility = None;
            return;
        }
        let window = editing
            .or_else(|| self.focused.and_then(|object| self.starr_window(object)))
            .or_else(|| self.starr_single());
        let Some(window) = window.filter(|w| w.logical[0] >= 320 && w.logical[1] >= 200) else {
            if let Some(window) = editing {
                self.starr_restore_preview(window);
            }
            self.starr.overlay = None;
            self.starr.accessibility = None;
            return;
        };
        let object = TaskObjectId(window.route.object);
        let Some(task) = self.tasks.get(&object).filter(|task| !task.suspended) else {
            self.starr.overlay = None;
            self.starr.accessibility = None;
            return;
        };
        let Some(root) = task.surface() else {
            self.starr.overlay = None;
            self.starr.accessibility = None;
            return;
        };
        let (logical, display) = if editing.is_some() {
            (window.logical, window.display)
        } else {
            let logical = [112, 48];
            let display = logical.map(|d| d * window.scale / 120);
            (logical, display)
        };
        if self
            .starr
            .overlay
            .as_ref()
            .is_none_or(|o| o.object != object || o.dimensions != (logical, display))
        {
            let above = task
                .layers
                .as_ref()
                .and_then(super::layers::Stream::top_surface)
                .unwrap_or(root);
            match Overlay::new(self, qh, object, root, above, logical, display) {
                Ok(overlay) => {
                    self.starr.redraw = true;
                    self.starr.overlay = Some(overlay);
                }
                Err(error) => {
                    self.starr_overlay_error(&error);
                    return;
                }
            }
        }
        let badge_active = self.starr.mapper.target().is_some();
        let changed = self.starr.badge_active != badge_active;
        self.starr.badge_active = badge_active;
        if self.starr.redraw || changed {
            self.starr.redraw = false;
            let frame = self.starr.edit.as_ref().map_or_else(
                || Frame::badge(badge_active),
                |edit| {
                    edit.draft.frame(
                        logical,
                        display,
                        self.starr.saving.is_some(),
                        self.starr.view_write.is_some(),
                        self.starr.view.show_badge,
                        self.starr.controls.enabled,
                        edit.zoom,
                        self.starr_zoom_available(window),
                        |b| self.starr.label(b),
                    )
                },
            );
            self.starr.overlay.as_mut().unwrap().stage(frame);
        }
        let drawn = match self.starr.overlay.as_mut().unwrap().draw_editor() {
            Ok(drawn) => drawn,
            Err(error) => {
                self.starr_overlay_error(&error);
                return;
            }
        };
        if drawn
            && let Some(frame) = &self.starr.overlay.as_ref().unwrap().frame
            && let Err(error) = self.starr_apply_zoom(object, frame.zoom)
        {
            self.starr_overlay_error(&error.to_string());
            return;
        }
        if self
            .starr
            .accessibility
            .as_ref()
            .is_none_or(|(target, _)| *target != object)
        {
            self.starr.accessibility = self
                .starr
                .service
                .as_ref()
                .and_then(|s| s.notify.try_clone().ok())
                .map(|wake| (object, Accessible::new(wake)));
        }
        if let Some((_, accessible)) = &mut self.starr.accessibility
            && let Some(frame) = &self.starr.overlay.as_ref().unwrap().frame
        {
            accessible.update(frame, self.focused == Some(object), drawn);
        }
    }

    fn starr_accessible_action(&mut self) {
        let Some((object, accessible)) = &self.starr.accessibility else {
            return;
        };
        let object = *object;
        let Some((i, command, activate)) = accessible
            .take_actions()
            .max_by_key(|(_, _, activate)| *activate)
        else {
            return;
        };
        if self.focused != Some(object) {
            return;
        }
        if command == editor::Command::Open && activate && self.starr.edit.is_none() {
            if let Some(window) = self.starr_window(object) {
                let _ = self.starr_open(window);
            }
        } else if let Some(edit) = &mut self.starr.edit
            && self
                .starr
                .overlay
                .as_ref()
                .and_then(|o| o.frame.as_ref())
                .and_then(|f| f.buttons.get(i))
                .is_some_and(|b| b.command == command)
        {
            edit.draft.focus = i + 1;
            self.starr.redraw = true;
            if activate {
                self.starr_editor_command(command, false);
            }
        }
    }

    fn starr_overlay_error(&mut self, error: &str) {
        eprintln!("Starr editor: {error}");
        self.starr.overlay = None;
        self.starr.accessibility = None;
        self.starr_drop_editor();
        self.starr_pause(msg::NO_PANEL);
    }

    pub fn starr_has_contacts(&self) -> bool {
        self.starr.gadget_reset.is_some() || self.starr.mapper.has_contacts()
    }

    fn starr_snapshot(&self, diagnostics: bool) -> Value {
        let selected = self
            .starr
            .selected
            .and_then(|r| self.starr_window(TaskObjectId(r.object)));
        let editing = self.starr.edit.as_ref();
        let geometry = editing
            .map(|e| e.window)
            .or(selected)
            .or_else(|| self.focused.and_then(|o| self.starr_window(o)))
            .or_else(|| self.starr_single());
        let calibrated =
            self.starr.target != PACKAGE || self.starr.store.active().reference.is_some();
        let can_enable = geometry.is_some_and(|window| {
            self.starr_canvas(window).is_some() && !self.text_input.starr_editor(window.route.task)
        }) && editing.is_none()
            && self.starr.saving.is_none()
            && self.starr.profile_error.is_none();
        let mut status = json!({
            "starr": starr_core::STARR_VERSION, "wire": starr_core::INPUT_ABI,
            "runtime": self.starr.droidloom_version, "image": self.starr.droidloom_version,
            "mode": self.starr.reason.get(), "language": starr_core::i18n::code(), "session": self.starr.session, "sequence": self.starr.sequence,
            "revision": self.starr.store.revision, "target": self.starr.target,
            "windows": self.starr_count(), "enabled": self.starr.selected.is_some(),
            "control_version": control::VERSION, "calibrated": calibrated, "can_enable": can_enable,
            "ready": self.direct_input.starr_generation().is_some(), "geometry": geometry,
            "capabilities": ["overlay_editor", "profiles_v2", "profile_transfer", "language", "frame_rate"],
            "editor_available": geometry.is_some(),
            "show_badge": self.starr.view.show_badge,
            "show_controls": self.starr.controls.enabled,
            "controls_visible": self.starr.controls_overlay.as_ref().and_then(|hud| hud.overlay.as_ref())
                .and_then(|hud| hud.frame.as_ref()).is_some_and(Frame::has_controls),
            "fps": self.starr.fps,
            "presented_fps": self.starr.fps_value,
            "submitted_fps": self.starr.submitted_fps,
            "requested_millihz": geometry.and_then(|w| self.tasks.get(&TaskObjectId(w.route.object))).map(|t| t.refresh_millihz),
            "editor_shortcut": "Ctrl+Shift+F9",
            "preview_zoom": editing.map_or(100, |edit| self.tasks.get(&TaskObjectId(edit.window.route.object))
                .map_or(100, |task| task.starr_zoom.percent())),
            "edit_id": editing.map(|e| e.id),
            "changed_ms": self.starr.changed, "counters": self.starr.counters,
            "capacity_rejections": self.starr.mapper.rejected(),
            "group_rejections": self.starr.mapper.group_conflicts(),
            "native_rejections": self.starr.mapper.native_conflicts(),
            "profiles": self.starr.store.profiles.len(),
            "elements": self.starr.store.active().elements.len(),
            "live_contacts": self.starr.mapper.contacts(),
            "player": self.starr.mapper.player(),
            "ring_samples": self.starr.tracker.samples,
            "ring_matches": self.starr.tracker.matches,
            "ring_micros": self.starr.tracker.micros,
        });
        if !diagnostics {
            if cfg!(feature = "starr-probe") || self.starr.target == PACKAGE {
                status["profile"] = json!(self.starr.legacy);
            }
            if !cfg!(feature = "starr-probe") {
                status["applications"] = json!(self.starr.applications.list());
                status["capabilities"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!("applications"));
            }
            status["active_profile"] = json!(self.starr.store.active_profile);
            status["draft_profile"] = json!(editing.map(|e| &e.draft.store.active_profile));
            status["profile_error"] = json!(
                self.starr
                    .profile_error
                    .is_some()
                    .then_some(msg::CHECK_FILE.get())
            );
        }
        status
    }

    fn starr_session(&self, session: u64) -> Result<(), Failure> {
        if self.starr.session == session {
            Ok(())
        } else {
            Err(control::failure("session", msg::RESTARTED.get()))
        }
    }

    fn starr_check_revision(&mut self, revision: u64) -> Result<(), Failure> {
        if self.starr.store.revision == revision {
            Ok(())
        } else {
            self.starr.counters.conflicts += 1;
            Err(control::failure("revision", msg::REVISION_CHANGED.get()))
        }
    }

    fn starr_save(
        &mut self,
        store: Store,
        reply: Option<(u64, SyncSender<Reply>)>,
    ) -> Result<(), Failure> {
        self.starr_write(store.revision, reply, || Ok(store))
    }

    fn starr_write(
        &mut self,
        revision: u64,
        reply: Option<(u64, SyncSender<Reply>)>,
        prepare: impl FnOnce() -> Result<Store, String> + Send + 'static,
    ) -> Result<(), Failure> {
        if self.starr.saving.is_some() {
            return Err(control::failure("busy", msg::WAIT_WRITE.get()));
        }
        self.starr_check_revision(revision)?;
        let revision = revision
            .checked_add(1)
            .ok_or_else(|| control::failure("revision", msg::REVISION_LIMIT.get()))?;
        let path = self
            .starr
            .path
            .clone()
            .ok_or_else(|| control::failure("io", msg::NO_PROFILES_DIR.get()))?;
        let notify = self
            .starr
            .service
            .as_ref()
            .ok_or_else(|| control::failure("io", msg::NO_CONTROL_CHANNEL.get()))?
            .notify
            .try_clone()
            .map_err(|e| control::failure("io", e.to_string()))?;
        let base = self.starr.stored_revision;
        let package = self.starr.store.active().package.clone();
        let (complete, result) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("starr-profile".into())
            .spawn(move || {
                let saved = match prepare() {
                    Ok(mut store) => {
                        store.ensure_presets();
                        store.revision = revision;
                        let result = profiles::save(&path, &store, base);
                        let actual = if result.is_ok() {
                            Ok(Some(store))
                        } else {
                            profiles::load_for(&path, &package)
                        };
                        Saved { result, actual }
                    }
                    Err(error) => Saved {
                        result: Err(error),
                        actual: profiles::load_for(&path, &package),
                    },
                };
                let _ = complete.send(saved);
                let _ = notify.send(&[1]);
            })
            .map_err(|e| control::failure("io", e.to_string()))?;
        self.starr_pause(msg::SAVING_PAUSED);
        self.starr.saving = Some(Save {
            reply,
            result,
            edit_id: self.starr.edit.as_ref().map(|e| e.id),
        });
        Ok(())
    }

    fn starr_saved(&mut self, save: Save, saved: Saved) {
        self.starr.redraw = true;
        match saved.actual {
            Ok(Some(actual)) => {
                self.starr.stored_revision = Some(actual.revision);
                self.starr.store = Arc::new(actual);
                self.starr.canvas.set(None);
                self.starr
                    .mapper
                    .install(self.starr.store.active(), &mut self.starr.out);
                self.starr.profile_error = None;
            }
            Ok(None) => {
                self.starr.stored_revision = None;
            }
            Err(error) => {
                self.starr.profile_error = Some(error);
            }
        }
        let result = match saved.result {
            Ok(()) => {
                if self
                    .starr
                    .edit
                    .as_ref()
                    .is_some_and(|e| Some(e.id) == save.edit_id)
                {
                    self.starr_close();
                } else {
                    self.starr_pause(msg::PAUSED);
                    self.starr.bump();
                }
                Ok(self.starr_snapshot(false))
            }
            Err(error) => {
                self.starr.counters.profile_errors += 1;
                self.starr.status(msg::SAVE_ERROR);
                if let Some(edit) = &mut self.starr.edit {
                    edit.draft.message = error.clone();
                    edit.draft.can_reload = self.starr.store.revision != edit.draft.store.revision;
                }
                Err(control::failure("io", error))
            }
        };
        if let Some((request, reply)) = save.reply {
            let _ = reply.send(Reply {
                version: control::VERSION,
                request_id: request,
                result,
            });
        }
    }

    fn starr_player(&mut self, urgent: bool) -> Option<Point> {
        let target = self.starr.mapper.target()?;
        let task = self.tasks.get_mut(&TaskObjectId(target.route.object))?;
        if task.package != starr_core::GAME_PACKAGE {
            return None;
        }
        self.starr
            .tracker
            .update(task.layers.as_mut(), target, task.buffer_size, urgent)
    }

    pub fn starr_pump_input(&mut self) {
        if self.starr.gadget_reset.is_some() {
            self.starr_emit();
        }
        if let Some(deadline) = self.starr.mapper.deadline()
            && let Ok(now) = monotonic_timestamp_nanos()
            && now >= deadline
        {
            self.starr_sync();
            self.starr.motion = Motion::default();
            let cursor = self.starr_aim_point(self.starr.aim_cursor);
            let player = self.starr_player(true);
            self.starr
                .mapper
                .sample(cursor, player, &mut self.starr.out);
            self.starr.mapper.tick(now, &mut self.starr.out);
            self.starr_emit();
            return;
        }
        if self.starr.motion.deadline().is_some() {
            if let Ok(now) = monotonic_timestamp_nanos()
                && let Some(point) = self.starr.motion.take_due(now)
            {
                let player = self.starr_player(false);
                self.starr
                    .mapper
                    .sample(Some(point), player, &mut self.starr.out);
                self.starr_emit();
            }
            return;
        }
        let player = self.starr_player(false);
        if self.starr.mapper.player() != player {
            self.starr.mapper.set_player(player, &mut self.starr.out);
            self.starr_emit();
        }
    }

    pub fn starr_pump(&mut self) {
        self.starr_sync();
        self.starr_pump_input();
        if let Some(write) = &self.starr.view_write
            && let Ok(saved) = write.result.try_recv()
        {
            let ViewWrite { change, reply, .. } = self.starr.view_write.take().unwrap();
            let mut failure = saved
                .as_ref()
                .err()
                .map(|error| control::failure("io", error.clone()));
            self.starr.redraw = true;
            let message = match (saved, change) {
                (Ok(()), ViewChange::Badge(view)) => {
                    self.starr.view = view;
                    self.starr.bump();
                    if view.show_badge {
                        msg::BADGE_SHOWN.get()
                    } else {
                        msg::BADGE_HIDDEN.get()
                    }
                    .into()
                }
                (Ok(()), ViewChange::Fps(fps)) => {
                    self.starr.fps = fps;
                    self.starr
                        .frame_settings
                        .insert(self.starr.target.clone(), fps);
                    if let Err(error) = self.update_output_refreshes() {
                        failure = Some(control::failure("display", error.to_string()));
                    }
                    if let Some(edit) = &mut self.starr.edit {
                        edit.draft.fps_command(FpsCommand::Cancel);
                    }
                    self.starr.bump();
                    msg::FPS_SAVED.get().into()
                }
                (Ok(()), ViewChange::Controls(controls)) => {
                    self.starr.controls = controls;
                    self.starr.bump();
                    if controls.enabled {
                        msg::HINTS_ON.get()
                    } else {
                        msg::HINTS_OFF.get()
                    }
                    .into()
                }
                (Err(error), _) => localized!(
                    "Не удалось сохранить настройки интерфейса. {error}",
                    "Could not save interface settings. {error}"
                ),
            };
            if let Some(edit) = &mut self.starr.edit {
                edit.draft.message = message;
            }
            if let Some((request_id, sender)) = reply {
                let _ = sender.send(Reply {
                    version: control::VERSION,
                    request_id,
                    result: failure.map_or_else(|| Ok(self.starr_snapshot(false)), Err),
                });
            }
        }
        if let Some(service) = &self.starr.service {
            while service.wake.recv(&mut [0]).is_ok() {}
        }
        self.starr_accessible_action();
        self.starr_exports();
        if let Some(save) = &self.starr.saving
            && let Ok(saved) = save.result.try_recv()
        {
            let save = self.starr.saving.take().unwrap();
            self.starr_saved(save, saved);
        }
        self.starr
            .transfers
            .retain(|_, t| Instant::now() < t.expires);
        for _ in 0..16 {
            let Some(event) = self
                .starr
                .service
                .as_ref()
                .and_then(|s| s.events.try_recv().ok())
            else {
                break;
            };
            match event {
                control::Event::Closed(client) => {
                    self.starr.transfers.remove(&client);
                    self.starr.exports.remove(&client);
                }
                control::Event::Command {
                    client,
                    request,
                    reply,
                } => {
                    let id = request.request_id;
                    if let Some(result) =
                        self.starr_command(client, request.command, (id, reply.clone()))
                    {
                        let _ = reply.send(Reply {
                            version: control::VERSION,
                            request_id: id,
                            result,
                        });
                    }
                }
            }
        }
    }
}

fn draft_store(starr: &Starr) -> Store {
    starr.edit.as_ref().unwrap().draft.store.clone()
}

impl App {
    fn starr_command(
        &mut self,
        client: u64,
        command: Command,
        reply: (u64, SyncSender<Reply>),
    ) -> Option<Result<Value, Failure>> {
        match command {
            Command::SetFps {
                session,
                limit,
                format,
                enabled,
            } => {
                let result = (|| {
                    self.starr_session(session)?;
                    if !self.starr_can_switch() {
                        return Err(control::failure("busy", msg::APP_BUSY.get()));
                    }
                    let fps = FpsSettings {
                        limit,
                        format,
                        enabled,
                        ..self.starr.fps
                    };
                    self.starr_write_view(ViewChange::Fps(fps), Some(reply))
                        .map_err(|error| control::failure("io", error))
                })();
                result.err().map(Err)
            }
            Command::SelectProfile {
                session,
                revision,
                profile_id,
            } => {
                let result = (|| {
                    self.starr_session(session)?;
                    self.starr_check_revision(revision)?;
                    if self.starr.edit.is_some() {
                        return Err(control::failure("busy", msg::CLOSE_OR_SELECT.get()));
                    }
                    if !self.starr.store.profiles.iter().any(|p| p.id == profile_id) {
                        return Err(control::failure("profile", msg::MISSING_LAYOUT.get()));
                    }
                    let mut store = (*self.starr.store).clone();
                    store.active_profile = profile_id;
                    self.starr_save(store, Some(reply))
                })();
                result.err().map(Err)
            }
            Command::FinishTransfer { transfer_id } => {
                let result = (|| {
                    self.starr_transfer(client, transfer_id)?;
                    let transfer = self.starr.transfers.remove(&client).unwrap();
                    if transfer.data.len() != transfer.size
                        || transfer.index != transfer.size.div_ceil(TRANSFER_CHUNK)
                    {
                        return Err(control::failure("transfer", msg::TRANSFER_INCOMPLETE.get()));
                    }
                    if !transfer.import {
                        return Ok(Some(json!({"sha256": transfer.hash})));
                    }
                    self.starr_check_revision(transfer.revision)?;
                    if self.starr.edit.is_some() {
                        return Err(control::failure("busy", msg::CLOSE_TO_IMPORT.get()));
                    }
                    let base = Arc::clone(&self.starr.store);
                    self.starr_write(transfer.revision, Some(reply), move || {
                        if hash(&transfer.data) != transfer.hash {
                            return Err(msg::CHECKSUM_CHANGED.get().into());
                        }
                        let mut profile = profiles::import(&transfer.data)?;
                        if profile.package != base.active().package {
                            return Err(msg::WRONG_APP.get().into());
                        }
                        if profiles::Preset::ALL
                            .iter()
                            .any(|p| p.name() == profile.name)
                        {
                            profile.name = base.available_name(&profile.name);
                        }
                        let mut store = (*base).clone();
                        store.profiles.push(profile);
                        Ok(store)
                    })?;
                    Ok(None)
                })();
                result.transpose()
            }
            Command::BeginTransfer {
                session,
                revision,
                transfer: TransferKind::Export { profile_id, draft },
            } => self
                .starr_export(client, session, revision, profile_id, draft, reply)
                .err()
                .map(Err),
            other => Some(self.starr_immediate(client, other)),
        }
    }

    fn starr_immediate(&mut self, client: u64, command: Command) -> Result<Value, Failure> {
        match command {
            Command::Hello | Command::GetState | Command::Subscribe => {}
            Command::Application {
                session,
                action,
                package,
            } => {
                self.starr_session(session)?;
                self.starr_application(action, &package)?;
            }
            Command::RefreshLanguage { session } => {
                self.starr_session(session)?;
                starr_core::i18n::Preference::load().apply();
                self.starr.controls_overlay = None;
                self.starr.redraw = true;
                if let Some(edit) = &mut self.starr.edit {
                    edit.draft.message.clear();
                }
                self.starr.bump();
            }
            Command::GetDiagnostics => return Ok(self.starr_snapshot(true)),
            Command::OpenEditor {
                session,
                task,
                profile_id,
            } => {
                self.starr_session(session)?;
                if self.starr.store.active_profile != profile_id {
                    return Err(control::failure("profile", msg::LAYOUT_CHANGED.get()));
                }
                let window = self
                    .focused
                    .and_then(|object| self.starr_window(object))
                    .filter(|window| window.route.task == task)
                    .ok_or_else(|| control::failure("focus", msg::FOCUS_STARR.get()))?;
                self.starr_open(window)?;
            }
            Command::ListProfiles { cursor } => {
                let profiles = &self.starr.store.profiles;
                let list: Vec<_> = profiles
                    .iter()
                    .skip(cursor)
                    .take(32)
                    .map(|p| json!({"id": p.id, "name": p.label()}))
                    .collect();
                let next = cursor.saturating_add(list.len());
                return Ok(json!({
                    "profiles": list,
                    "cursor": (next < profiles.len()).then_some(next),
                    "revision": self.starr.store.revision,
                    "active_profile": self.starr.store.active_profile,
                }));
            }
            Command::BeginTransfer {
                session,
                revision,
                transfer,
            } => {
                self.starr_session(session)?;
                self.starr_check_revision(revision)?;
                if self.starr.transfers.contains_key(&client) {
                    return Err(control::failure("transfer", msg::FINISH_TRANSFER.get()));
                }
                let TransferKind::Import { size, sha256 } = transfer else {
                    unreachable!()
                };
                if !(1..=profiles::STORE_LIMIT).contains(&size)
                    || sha256.len() != 64
                    || !sha256.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err(control::failure("transfer", msg::BAD_HASH_SIZE.get()));
                }
                let hash = sha256.to_ascii_lowercase();
                self.starr.next_token += 1;
                let id = self.starr.next_token;
                self.starr.transfers.insert(
                    client,
                    Transfer {
                        id,
                        revision,
                        data: Vec::new(),
                        hash: hash.clone(),
                        size,
                        index: 0,
                        import: true,
                        expires: Instant::now() + Duration::from_secs(30),
                    },
                );
                return Ok(json!({"transfer_id": id, "size": size, "sha256": hash}));
            }
            Command::TransferChunk {
                transfer_id,
                index,
                data,
            } => {
                let result = (|| {
                    let transfer = self.starr_transfer(client, transfer_id)?;
                    if index != transfer.index
                        || index >= transfer.size.div_ceil(TRANSFER_CHUNK)
                        || data.is_some() != transfer.import
                    {
                        return Err(control::failure("transfer", msg::UNEXPECTED_CHUNK.get()));
                    }
                    let offset = index * TRANSFER_CHUNK;
                    let size = (transfer.size - offset).min(TRANSFER_CHUNK);
                    let mut answer = json!({"index": index});
                    if let Some(data) = data {
                        transfer.data.extend(control::decode_chunk(&data, size)?);
                    } else {
                        answer["data"] =
                            json!(control::encode_chunk(&transfer.data[offset..offset + size]));
                    }
                    transfer.index += 1;
                    transfer.expires = Instant::now() + Duration::from_secs(30);
                    Ok(answer)
                })();
                if result.is_err()
                    && self
                        .starr
                        .transfers
                        .get(&client)
                        .is_some_and(|t| t.id == transfer_id)
                {
                    self.starr.transfers.remove(&client);
                }
                return result;
            }
            Command::CancelTransfer { transfer_id } => {
                self.starr_transfer(client, transfer_id)?;
                self.starr.transfers.remove(&client);
            }
            Command::SetEnabled { session, enabled } => {
                self.starr_session(session)?;
                if enabled {
                    let window = self
                        .starr_single()
                        .ok_or_else(|| control::failure("target", msg::ONE_WINDOW.get()))?;
                    self.starr_enable(window)?;
                } else {
                    self.starr_pause(msg::PAUSED);
                }
            }
            #[cfg(feature = "starr-probe")]
            Command::ProbeDisconnect => {
                if self.starr.mapper.target().is_none() {
                    return Err(control::failure("target", msg::FOCUS_PROBE.get()));
                }
                self.starr_fault();
            }
            #[cfg(feature = "starr-probe")]
            Command::ProbeClipboard { milliseconds } => {
                self.starr.clipboard_delay =
                    Some(Instant::now() + Duration::from_millis(milliseconds.min(10_000)));
            }
            Command::BeginEdit { .. }
            | Command::CancelEdit { .. }
            | Command::BeginCalibration { .. }
            | Command::CapturePoint { .. }
            | Command::BeginPlacement { .. }
            | Command::SetPlacementParameters { .. }
            | Command::ApplyProfile { .. } => {
                return Err(control::failure("version", msg::EDIT_V2.get()));
            }
            Command::SetFps { .. }
            | Command::SelectProfile { .. }
            | Command::FinishTransfer { .. } => unreachable!(),
        }
        Ok(self.starr_snapshot(false))
    }

    fn starr_export(
        &mut self,
        client: u64,
        session: u64,
        revision: u64,
        profile_id: String,
        draft: bool,
        (request, reply): (u64, SyncSender<Reply>),
    ) -> Result<(), Failure> {
        self.starr_session(session)?;
        self.starr_check_revision(revision)?;
        if self.starr.transfers.contains_key(&client) || self.starr.exports.contains_key(&client) {
            return Err(control::failure("transfer", msg::FINISH_TRANSFER.get()));
        }
        let store = if draft {
            Arc::new(
                self.starr
                    .edit
                    .as_ref()
                    .ok_or_else(|| control::failure("editor", msg::DRAFT_CLOSED.get()))?
                    .draft
                    .store
                    .clone(),
            )
        } else {
            Arc::clone(&self.starr.store)
        };
        let notify = self
            .starr
            .service
            .as_ref()
            .unwrap()
            .notify
            .try_clone()
            .map_err(|e| control::failure("io", e.to_string()))?;
        let (done, result) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("starr-export".into())
            .spawn(move || {
                let encoded = store
                    .profiles
                    .iter()
                    .find(|p| p.id == profile_id)
                    .ok_or_else(|| msg::MISSING_LAYOUT.get().to_string())
                    .and_then(profiles::export)
                    .map(|data| {
                        let hash = hash(&data);
                        (data, hash)
                    });
                let _ = done.send(encoded);
                let _ = notify.send(&[1]);
            })
            .map_err(|e| control::failure("io", e.to_string()))?;
        self.starr.exports.insert(
            client,
            Export {
                revision,
                request,
                reply,
                result,
            },
        );
        Ok(())
    }

    fn starr_exports(&mut self) {
        let ready: Vec<_> = self
            .starr
            .exports
            .iter()
            .filter_map(|(&client, e)| e.result.try_recv().ok().map(|result| (client, result)))
            .collect();
        for (client, result) in ready {
            let export = self.starr.exports.remove(&client).unwrap();
            let result = result
                .map_err(|e| control::failure("transfer", e))
                .map(|(data, hash)| {
                    self.starr.next_token += 1;
                    let id = self.starr.next_token;
                    let size = data.len();
                    let reply = json!({"transfer_id": id, "size": size, "sha256": hash});
                    self.starr.transfers.insert(
                        client,
                        Transfer {
                            id,
                            size,
                            data,
                            hash,
                            revision: export.revision,
                            index: 0,
                            expires: Instant::now() + Duration::from_secs(30),
                            import: false,
                        },
                    );
                    reply
                });
            let _ = export.reply.send(Reply {
                version: control::VERSION,
                request_id: export.request,
                result,
            });
        }
    }

    fn starr_transfer(&mut self, client: u64, id: u64) -> Result<&mut Transfer, Failure> {
        self.starr
            .transfers
            .get_mut(&client)
            .filter(|t| t.id == id && Instant::now() < t.expires)
            .ok_or_else(|| control::failure("transfer", msg::TRANSFER_EXPIRED.get()))
    }
}

fn hash(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(data))
}
