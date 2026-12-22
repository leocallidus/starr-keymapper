use starr_core::{i18n::Preference, msg};
mod discovery;
mod frame_rate;
mod transfer;

use discovery::{Application, Presence};
use gtk::{gio, glib, prelude::*};
use serde_json::Value;
use starr_core::control::{Client, Command, Failure, failure};
use starr_core::{GAME_PACKAGE, apps::Action as AppAction};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::Duration,
};
use transfer::Mode;

const APP_ID: &str = "org.starrkeymapper.Settings";

enum Event {
    Response(Command, Result<Value, Failure>),
    Detect(Presence, Vec<Application>, bool),
    Launch(Result<(), &'static str>),
    Transfer {
        imported: bool,
        result: Result<(), String>,
    },
}

struct Ui {
    frame_rate: frame_rate::Panel,
    window: gtk::ApplicationWindow,
    status: gtk::Label,
    connection: gtk::Label,
    app_title: gtk::Label,
    apps: gtk::DropDown,
    app_names: gtk::StringList,
    app_ids: Vec<String>,
    installed: Vec<Application>,
    add_app: gtk::Button,
    remove_app: gtk::Button,
    picker: gtk::Box,
    details: gtk::Box,
    picker_title: gtk::Label,
    search: gtk::SearchEntry,
    results: gtk::Box,
    picker_cancel: gtk::Button,
    owner: std::rc::Weak<RefCell<Ui>>,
    message: gtk::Label,
    hint: gtk::Label,
    open: gtk::Button,
    enable: gtk::Button,
    scan: gtk::Button,
    profiles: gtk::DropDown,
    profile_names: gtk::StringList,
    profile_ids: Vec<String>,
    activate: gtk::Button,
    import: gtk::Button,
    export: gtk::Button,
    export_draft: gtk::Button,
    diagnostic: gtk::Button,
    state: Value,
    presence: Option<Presence>,
    stock_presenter: bool,
    scanned_profiles: Option<(u64, u64)>,
    wanted_profile: Option<String>,
    busy: bool,
    polling: bool,
    scanning: bool,
    launching: bool,
    transferring: bool,
    send: SyncSender<Command>,
    emit: mpsc::Sender<Event>,
}

fn detect() -> Event {
    let (presence, apps) = discovery::detect();
    let stock = presence != Presence::Missing && discovery::uses_stock_presenter();
    Event::Detect(presence, apps, stock)
}

fn control_worker(mailbox: Receiver<Command>, output: mpsc::Sender<Event>) {
    let mut client = None;
    for command in mailbox {
        let result = (|| {
            if client.is_none() {
                let mut connected =
                    Client::connect().map_err(|e| failure("connection", e.to_string()))?;
                let hello = connected.request(Command::Hello)?;
                if !hello["wire"]
                    .as_u64()
                    .and_then(|wire| u16::try_from(wire).ok())
                    .is_some_and(starr_core::supports_input_abi)
                    || hello["session"].as_u64().is_none_or(|value| value == 0)
                {
                    return Err(failure("version", msg::INCOMPATIBLE.get()));
                }
                client = Some(connected);
            }
            client.as_mut().unwrap().request(command.clone())
        })();
        if result.as_ref().is_err_and(|e| e.code == "connection") {
            client = None;
        }
        if output.send(Event::Response(command, result)).is_err() {
            break;
        }
    }
}

impl Ui {
    fn package(&self) -> &str {
        self.state["target"].as_str().unwrap_or(GAME_PACKAGE)
    }

    fn app_name(&self, package: &str) -> String {
        if package == GAME_PACKAGE {
            return "Brawl Stars".into();
        }
        self.installed
            .iter()
            .find(|app| app.package == package)
            .map_or_else(|| package.to_owned(), |app| app.name.clone())
    }

    fn sync_apps(&mut self) {
        let names = self.state["applications"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        self.app_ids = names;
        let labels = self
            .app_ids
            .iter()
            .map(|id| {
                let name = self.app_name(id);
                let label = if self
                    .installed
                    .iter()
                    .any(|a| a.package != *id && a.name == name)
                {
                    format!("{name} · {id}")
                } else {
                    name
                };
                if label.chars().count() > 32 {
                    format!("{}…", label.chars().take(31).collect::<String>())
                } else {
                    label
                }
            })
            .collect::<Vec<_>>();
        self.app_names.splice(
            0,
            self.app_names.n_items(),
            &labels.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        self.apps.set_selected(
            self.app_ids
                .iter()
                .position(|id| id == self.package())
                .unwrap_or_default() as u32,
        );
        self.rebuild_picker();
    }

    fn change_app(&mut self, action: AppAction, package: String) {
        self.send(Command::Application {
            session: self.session(),
            action,
            package,
        });
    }

    fn scan_apps(&mut self) {
        if !self.scanning {
            self.scanning = true;
            let outgoing = self.emit.clone();
            thread::spawn(move || {
                let _ = outgoing.send(detect());
            });
        }
    }

    fn rebuild_picker(&self) {
        if !self.picker.is_visible() {
            return;
        }
        while let Some(row) = self.results.first_child() {
            self.results.remove(&row);
        }
        let search = self.search.text().trim().to_lowercase();
        let mut available = false;
        for app in &self.installed {
            if self.app_ids.contains(&app.package) {
                continue;
            }
            available = true;
            if !app.name.to_lowercase().contains(&search)
                && !app.package.to_lowercase().contains(&search)
            {
                continue;
            }
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            let labels = gtk::Box::new(gtk::Orientation::Vertical, 2);
            labels.set_hexpand(true);
            let name = label(&app.name);
            name.add_css_class("heading");
            labels.append(&name);
            let id = label(&app.package);
            id.add_css_class("dim-label");
            labels.append(&id);
            row.append(&labels);
            let button = gtk::Button::with_label(msg::ADD.get());
            button.set_valign(gtk::Align::Center);
            button.update_property(&[gtk::accessible::Property::Label(&format!(
                "{} · {}",
                msg::ADD.get(),
                app.name
            ))]);
            let weak = self.owner.clone();
            let package = app.package.clone();
            button.connect_clicked(move |_| {
                if let Some(ui) = weak.upgrade() {
                    let mut ui = ui.borrow_mut();
                    ui.change_app(AppAction::Add, package.clone());
                    ui.refresh();
                }
            });
            row.append(&button);
            self.results.append(&row);
        }
        if self.results.first_child().is_none() {
            let text = if self.scanning {
                msg::CHECK_RUNTIME.get()
            } else if self.installed.is_empty() {
                self.presence
                    .map_or(msg::CATALOG_PENDING.get(), Presence::text)
            } else if available {
                msg::NO_MATCHES.get()
            } else {
                msg::NO_APPS.get()
            };
            self.results.append(&label(text));
        }
    }

    fn session(&self) -> u64 {
        self.state["session"].as_u64().unwrap_or(0)
    }

    fn revision(&self) -> u64 {
        self.state["revision"].as_u64().unwrap_or(0)
    }

    fn has(&self, feature: &str) -> bool {
        self.state["capabilities"]
            .as_array()
            .is_some_and(|values| values.iter().any(|v| v == feature))
    }

    fn send(&mut self, command: Command) {
        let poll = matches!(command, Command::GetState);
        if self.send.try_send(command).is_ok() {
            if poll {
                self.polling = true;
            } else {
                self.busy = true;
            }
        }
    }

    fn selected(&self) -> Option<String> {
        self.profile_ids
            .get(self.profiles.selected() as usize)
            .cloned()
    }

    fn refresh(&self) {
        let online = self.session() != 0;
        let editor = self.has("overlay_editor");
        let transfers = self.has("profile_transfer");
        let ready = !self.busy && !self.transferring;
        let editing = self.state["edit_id"].is_u64();
        let enabled = self.state["enabled"] == true;
        let choice = self.selected();
        let title = if online && !editor {
            msg::OUTDATED.get()
        } else if let Some(error) = self.state["profile_error"].as_str() {
            error
        } else if online {
            self.state["mode"].as_str().unwrap_or(msg::PAUSED.get())
        } else if self.stock_presenter {
            msg::STOCK.get()
        } else {
            msg::WAITING.get()
        };
        self.status.set_text(title);
        let game = self.package() == GAME_PACKAGE;
        let installed = self
            .installed
            .iter()
            .any(|app| app.package == self.package());
        let present = if !game && !self.installed.is_empty() {
            if installed {
                msg::APP_AVAILABLE.get()
            } else {
                msg::APP_MISSING.get()
            }
        } else {
            self.presence
                .map_or(msg::CHECK_RUNTIME.get(), Presence::text)
        };
        self.app_title.set_text(&self.app_name(self.package()));
        self.apps.set_tooltip_text(Some(self.package()));
        self.app_title.set_tooltip_text(Some(self.package()));
        self.connection.set_text(present);
        let manage = self.has("applications") && ready && !editing && !self.launching;
        let picking = self.picker.is_visible();
        self.details.set_visible(!picking);
        self.apps.set_sensitive(manage && !picking);
        self.remove_app.set_sensitive(manage && !picking && !game);
        self.remove_app.set_tooltip_text(Some(if game {
            msg::PINNED.get()
        } else {
            msg::REMOVE_HINT.get()
        }));
        self.add_app
            .set_sensitive(manage && !self.picker.is_visible());
        self.results.set_sensitive(manage);
        self.hint.set_text(if online && !editor {
            msg::UPDATE_HINT.get()
        } else if !online && self.stock_presenter {
            msg::STOCK_HINT.get()
        } else if !online {
            msg::RESTART_HINT.get()
        } else if !game {
            msg::APP_SHORTCUTS.get()
        } else if self.state["windows"].as_u64().unwrap_or(0) > 1 {
            msg::WINDOW_HINT.get()
        } else {
            msg::SHORTCUTS.get()
        });
        self.open.set_sensitive(
            !self.launching
                && (self.has("applications") || self.state["target"] != starr_core::PROBE_PACKAGE)
                && (installed
                    || matches!(
                        self.presence,
                        None | Some(Presence::Stopped | Presence::Catalog)
                    )),
        );
        self.open.set_label(match (game, self.launching) {
            (true, true) => msg::OPENING.get(),
            (true, false) => msg::OPEN_GAME.get(),
            (false, true) => msg::APP_OPENING.get(),
            (false, false) => msg::OPEN_APP.get(),
        });
        self.enable.set_sensitive(
            editor
                && ready
                && !editing
                && (enabled || self.state["windows"] == 1 && self.state["can_enable"] == true),
        );
        self.enable.set_label(if enabled {
            msg::PAUSE.get()
        } else {
            msg::ENABLE_CONTROLS.get()
        });
        self.frame_rate.row.set_visible(self.has("frame_rate"));
        self.frame_rate.row.set_sensitive(ready && !editing);
        self.scan.set_sensitive(!self.scanning);
        self.diagnostic.set_sensitive(online && !self.busy);
        self.profiles.set_sensitive(self.has("profiles_v2"));
        self.activate.set_sensitive(
            ready
                && !editing
                && self.has("profiles_v2")
                && choice
                    .as_ref()
                    .is_some_and(|id| self.state["active_profile"] != *id),
        );
        self.import.set_sensitive(ready && transfers && !editing);
        self.export
            .set_sensitive(ready && transfers && choice.is_some());
        self.export_draft.set_visible(editing && transfers);
        self.export_draft
            .set_sensitive(ready && self.state["draft_profile"].is_string());
    }

    fn response(&mut self, command: Command, result: Result<Value, Failure>) {
        if matches!(command, Command::GetState) {
            self.polling = false;
        } else {
            self.busy = false;
        }
        let value = match result {
            Ok(value) => value,
            Err(error) => {
                if matches!(error.code.as_str(), "connection" | "version") {
                    self.state = Value::Null;
                    self.picker.set_visible(false);
                    self.scanned_profiles = None;
                    self.profile_ids.clear();
                    self.profile_names
                        .splice(0, self.profile_names.n_items(), &[]);
                }
                if matches!(command, Command::Application { .. }) {
                    self.sync_apps();
                }
                if !matches!(command, Command::GetState) || error.code == "version" {
                    self.message.set_text(&error.message);
                }
                return;
            }
        };
        match command {
            Command::GetDiagnostics => {
                let mut report = value;
                if let Some(fields) = report.as_object_mut() {
                    for key in [
                        "session",
                        "profile",
                        "profile_error",
                        "calibration",
                        "placement",
                        "active_profile",
                        "draft_profile",
                    ] {
                        fields.remove(key);
                    }
                    fields.insert(
                        "settings".into(),
                        Value::String(env!("CARGO_PKG_VERSION").into()),
                    );
                    if let Some(presence) = self.presence {
                        fields.insert("catalog".into(), Value::String(presence.text().into()));
                    }
                }
                let text = serde_json::to_string_pretty(&report).unwrap_or_default();
                gtk::prelude::WidgetExt::display(&self.window)
                    .clipboard()
                    .set_text(&text);
                self.message.set_text(msg::DIAGNOSTICS_COPIED.get());
            }
            Command::ListProfiles { cursor } => {
                if value["revision"].as_u64() != Some(self.revision()) {
                    self.scanned_profiles = None;
                    return;
                }
                if cursor == 0 {
                    self.wanted_profile = value["active_profile"].as_str().map(str::to_owned);
                    self.profile_ids.clear();
                    self.profile_names
                        .splice(0, self.profile_names.n_items(), &[]);
                }
                if let Some(profiles) = value["profiles"].as_array() {
                    for p in profiles {
                        if let (Some(id), Some(name)) = (p["id"].as_str(), p["name"].as_str()) {
                            self.profile_ids.push(id.into());
                            self.profile_names.append(name);
                        }
                    }
                }
                if let Some(next) = value["cursor"].as_u64() {
                    self.send(Command::ListProfiles {
                        cursor: next as usize,
                    });
                } else {
                    let select = self
                        .wanted_profile
                        .as_deref()
                        .and_then(|id| {
                            self.profile_ids
                                .iter()
                                .position(|candidate| candidate == id)
                        })
                        .or_else(|| {
                            self.profile_ids
                                .iter()
                                .position(|candidate| value["active_profile"] == *candidate)
                        });
                    self.profiles
                        .set_selected(select.map_or(gtk::INVALID_LIST_POSITION, |i| i as u32));
                    self.scanned_profiles = Some((self.session(), self.revision()));
                }
            }
            _ => {
                let switched = self.state["target"] != value["target"];
                let changed = switched || self.state["applications"] != value["applications"];
                if switched {
                    self.profile_ids.clear();
                    self.profile_names
                        .splice(0, self.profile_names.n_items(), &[]);
                    self.scanned_profiles = None;
                    self.message.set_text("");
                }
                if let Command::Application { action, .. } = command {
                    self.picker.set_visible(false);
                    self.message.set_text(match action {
                        AppAction::Add => msg::APP_ADDED.get(),
                        AppAction::Remove => msg::APP_REMOVED.get(),
                        AppAction::Select => "",
                    });
                }
                if self.state["active_profile"] != value["active_profile"]
                    && let Some(i) = self
                        .profile_ids
                        .iter()
                        .position(|id| value["active_profile"] == *id)
                {
                    self.profiles.set_selected(i as u32);
                }
                if (switched
                    || self.state["session"] != value["session"]
                    || self.state["fps"] != value["fps"])
                    && let Ok(fps) = serde_json::from_value(value["fps"].clone())
                {
                    self.frame_rate.load(fps);
                }
                if matches!(command, Command::SetFps { .. }) {
                    self.message.set_text(msg::FPS_SAVED.get());
                }
                self.state = value;
                if changed {
                    self.sync_apps();
                }
            }
        }
    }
}

fn label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    label
}

fn connect(button: &gtk::Button, ui: &Rc<RefCell<Ui>>, action: impl Fn(&mut Ui) + 'static) {
    let weak = Rc::downgrade(ui);
    button.connect_clicked(move |_| {
        if let Some(ui) = weak.upgrade() {
            let mut ui = ui.borrow_mut();
            action(&mut ui);
            ui.refresh();
        }
    });
}

fn transfer_dialog(ui: &Rc<RefCell<Ui>>, button: &gtk::Button, import: bool, draft: bool) {
    let weak = Rc::downgrade(ui);
    button.connect_clicked(move |_| {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let (session, revision, parent, mode) = {
            let ui = ui.borrow();
            let mode = if import {
                Mode::Import
            } else {
                let id = if draft {
                    ui.state["draft_profile"].as_str().map(str::to_owned)
                } else {
                    ui.selected()
                };
                let Some(profile_id) = id else {
                    return;
                };
                Mode::Export { profile_id, draft }
            };
            (ui.session(), ui.revision(), ui.window.clone(), mode)
        };
        let dialog = gtk::FileDialog::builder()
            .title(if import {
                msg::IMPORT_TITLE.get()
            } else {
                msg::EXPORT_TITLE.get()
            })
            .modal(true)
            .build();
        dialog.set_initial_name(Some(msg::EXPORT_FILENAME.get()));
        ui.borrow_mut().transferring = true;
        ui.borrow().refresh();
        let weak = Rc::downgrade(&ui);
        let done = move |result: Result<gio::File, glib::Error>| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut ui = ui.borrow_mut();
            match result {
                Ok(file) => {
                    let Some(path) = file.path() else {
                        ui.transferring = false;
                        ui.message.set_text(msg::LOCAL_ONLY.get());
                        ui.refresh();
                        return;
                    };
                    let output = ui.emit.clone();
                    thread::spawn(move || {
                        let result = transfer::file(&path, mode, session, revision);
                        let _ = output.send(Event::Transfer {
                            imported: import,
                            result,
                        });
                    });
                }
                Err(error) => {
                    ui.transferring = false;
                    if !error.matches(gtk::DialogError::Dismissed)
                        && !error.matches(gtk::DialogError::Cancelled)
                    {
                        ui.message.set_text(&error.to_string());
                    }
                    ui.refresh();
                }
            }
        };
        if import {
            dialog.open(Some(&parent), gio::Cancellable::NONE, done);
        } else {
            dialog.save(Some(&parent), gio::Cancellable::NONE, done);
        }
    });
}

fn build(app: &gtk::Application) {
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }
    let preference = Preference::load();
    preference.apply();
    let body = gtk::Box::new(gtk::Orientation::Vertical, 15);
    body.set_margin_top(24);
    body.set_margin_bottom(24);
    body.set_margin_start(24);
    body.set_margin_end(24);
    let brand = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let logo = gtk::Image::from_icon_name(APP_ID);
    logo.set_pixel_size(44);
    brand.append(&logo);
    let titles = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let app_title = label("Brawl Stars");
    app_title.add_css_class("title-1");
    app_title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    app_title.set_lines(1);
    titles.append(&app_title);
    let connection = label(msg::CHECK_RUNTIME.get());
    connection.add_css_class("dim-label");
    titles.append(&connection);
    titles.set_hexpand(true);
    brand.append(&titles);
    let languages = [Preference::Auto, Preference::En, Preference::Ru];
    let selected_language =
        Cell::new(languages.iter().position(|p| *p == preference).unwrap() as u32);
    let language_label = label(msg::LANGUAGE.get());
    language_label.set_wrap(false);
    let language_options = gtk::StringList::new(&[msg::AUTOMATIC.get(), "English", "Русский"]);
    let language = gtk::DropDown::builder().model(&language_options).build();
    language.set_selected(selected_language.get());
    language.update_property(&[gtk::accessible::Property::Label(msg::LANGUAGE.get())]);
    brand.append(&language_label);
    language.set_valign(gtk::Align::Center);
    brand.append(&language);
    body.append(&brand);

    let app_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let app_names = gtk::StringList::new(&[]);
    let apps = gtk::DropDown::builder()
        .model(&app_names)
        .enable_search(true)
        .build();
    apps.set_hexpand(true);
    apps.update_property(&[gtk::accessible::Property::Label(msg::APPLICATIONS.get())]);
    let add_app = gtk::Button::with_label(msg::ADD_APP.get());
    let remove_app = gtk::Button::with_label(msg::REMOVE_APP.get());
    app_row.append(&apps);
    app_row.append(&add_app);
    app_row.append(&remove_app);
    body.append(&app_row);
    let picker = gtk::Box::new(gtk::Orientation::Vertical, 10);
    picker.set_visible(false);
    let picker_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let picker_title = label(msg::INSTALLED.get());
    picker_title.add_css_class("heading");
    picker_title.set_hexpand(true);
    let picker_cancel = gtk::Button::with_label(msg::CLOSE.get());
    picker_head.append(&picker_title);
    picker_head.append(&picker_cancel);
    picker.append(&picker_head);
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some(msg::SEARCH_APPS.get()));
    picker.append(&search);
    let results = gtk::Box::new(gtk::Orientation::Vertical, 10);
    picker.append(
        &gtk::ScrolledWindow::builder()
            .min_content_height(236)
            .vexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&results)
            .build(),
    );
    body.append(&picker);

    let details = gtk::Box::new(gtk::Orientation::Vertical, 15);
    let status = label(msg::CHECK_PRESENTER.get());
    status.add_css_class("heading");
    details.append(&status);
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let open = gtk::Button::with_label(msg::OPEN_GAME.get());
    open.add_css_class("suggested-action");
    let enable = gtk::Button::with_label(msg::ENABLE_CONTROLS.get());
    actions.append(&open);
    actions.append(&enable);
    details.append(&actions);
    let hint = label("");
    hint.add_css_class("dim-label");
    details.append(&hint);
    details.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    let title = label(msg::LAYOUTS.get());
    title.add_css_class("heading");
    details.append(&title);
    let choice = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let profile_names = gtk::StringList::new(&[]);
    let profiles = gtk::DropDown::builder()
        .model(&profile_names)
        .enable_search(true)
        .build();
    profiles.set_hexpand(true);
    profiles.update_property(&[gtk::accessible::Property::Label(msg::LAYOUT_LABEL.get())]);
    let activate = gtk::Button::with_label(msg::ACTIVATE.get());
    choice.append(&profiles);
    choice.append(&activate);
    details.append(&choice);
    let files = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let import = gtk::Button::with_label(msg::IMPORT.get());
    let export = gtk::Button::with_label(msg::EXPORT.get());
    let draft = gtk::Button::with_label(msg::EXPORT_DRAFT.get());
    for button in [&import, &export, &draft] {
        files.append(button);
    }
    details.append(&files);
    let frame_rate = frame_rate::Panel::new();
    let apply_fps = frame_rate.apply.clone();
    details.append(&frame_rate.row);
    body.append(&details);
    let message = label("");
    body.append(&message);
    body.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let scan = gtk::Button::with_label(msg::RESCAN.get());
    let diagnostic = gtk::Button::with_label(msg::DIAGNOSTICS.get());
    footer.append(&scan);
    footer.append(&diagnostic);
    body.append(&footer);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&body)
        .build();
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Starr Keymapper")
        .default_width(640)
        .default_height(680)
        .child(&scroll)
        .build();
    window.set_icon_name(Some(APP_ID));
    let (send, commands) = mpsc::sync_channel(4);
    let (emit, events) = mpsc::channel();
    let answers = emit.clone();
    thread::spawn(move || control_worker(commands, answers));

    let ui = Rc::new(RefCell::new(Ui {
        frame_rate,
        window: window.clone(),
        app_title,
        apps: apps.clone(),
        app_names,
        app_ids: Vec::new(),
        installed: Vec::new(),
        add_app: add_app.clone(),
        remove_app: remove_app.clone(),
        picker,
        details,
        picker_title,
        search: search.clone(),
        results,
        picker_cancel: picker_cancel.clone(),
        owner: std::rc::Weak::new(),
        status,
        connection,
        message,
        hint,
        open: open.clone(),
        enable: enable.clone(),
        scan: scan.clone(),
        profiles: profiles.clone(),
        profile_names,
        profile_ids: Vec::new(),
        activate: activate.clone(),
        import: import.clone(),
        export: export.clone(),
        export_draft: draft.clone(),
        diagnostic: diagnostic.clone(),
        state: Value::Null,
        presence: None,
        stock_presenter: false,
        scanned_profiles: None,
        wanted_profile: None,
        busy: false,
        polling: false,
        scanning: true,
        launching: false,
        transferring: false,
        send,
        emit: emit.clone(),
    }));
    ui.borrow_mut().owner = Rc::downgrade(&ui);
    connect(&add_app, &ui, |ui| {
        ui.search.set_text("");
        ui.message.set_text("");
        ui.picker.set_visible(true);
        ui.scan_apps();
        ui.rebuild_picker();
        ui.search.grab_focus();
    });
    connect(&picker_cancel, &ui, |ui| ui.picker.set_visible(false));
    connect(&remove_app, &ui, |ui| {
        let package = ui.package().to_owned();
        if package != GAME_PACKAGE {
            ui.change_app(AppAction::Remove, package);
        }
    });
    let weak = Rc::downgrade(&ui);
    search.connect_search_changed(move |_| {
        if let Some(ui) = weak.upgrade()
            && let Ok(ui) = ui.try_borrow()
        {
            ui.rebuild_picker();
        }
    });
    let weak = Rc::downgrade(&ui);
    apps.connect_selected_notify(move |choice| {
        if let Some(ui) = weak.upgrade()
            && let Ok(mut ui) = ui.try_borrow_mut()
            && let Some(id) = ui.app_ids.get(choice.selected() as usize).cloned()
            && id != ui.package()
        {
            ui.change_app(AppAction::Select, id);
            ui.refresh();
        }
    });
    connect(&enable, &ui, |ui| {
        ui.send(Command::SetEnabled {
            session: ui.session(),
            enabled: ui.state["enabled"] != true,
        })
    });
    connect(&activate, &ui, |ui| {
        if let Some(profile_id) = ui.selected() {
            ui.send(Command::SelectProfile {
                session: ui.session(),
                revision: ui.revision(),
                profile_id,
            });
        }
    });
    let weak = Rc::downgrade(&ui);
    profiles.connect_selected_notify(move |_| {
        if let Some(ui) = weak.upgrade()
            && let Ok(ui) = ui.try_borrow()
        {
            ui.refresh();
        }
    });
    let weak = Rc::downgrade(&ui);
    language.connect_selected_notify(move |choice| {
        let Some(ui) = weak.upgrade() else { return };
        // Changing the label of the automatic option may notify selection again.
        let Ok(mut ui) = ui.try_borrow_mut() else {
            return;
        };
        let index = choice.selected();
        let Some(&next) = languages.get(index as usize) else {
            return;
        };
        if index == selected_language.get() {
            return;
        }
        if let Err(error) = next.save() {
            choice.set_selected(selected_language.get());
            ui.message
                .set_text(&format!("{} · {error}", msg::SAVE_LANGUAGE.get()));
            return;
        }
        next.apply();
        selected_language.set(index);
        language_options.splice(0, 1, &[msg::AUTOMATIC.get()]);
        choice.set_selected(index);
        language_label.set_text(msg::LANGUAGE.get());
        choice.update_property(&[gtk::accessible::Property::Label(msg::LANGUAGE.get())]);
        title.set_text(msg::LAYOUTS.get());
        ui.frame_rate.translate();
        ui.profiles
            .update_property(&[gtk::accessible::Property::Label(msg::LAYOUT_LABEL.get())]);
        ui.apps
            .update_property(&[gtk::accessible::Property::Label(msg::APPLICATIONS.get())]);
        ui.add_app.set_label(msg::ADD_APP.get());
        ui.remove_app.set_label(msg::REMOVE_APP.get());
        ui.picker_title.set_text(msg::INSTALLED.get());
        ui.picker_cancel.set_label(msg::CLOSE.get());
        ui.search.set_placeholder_text(Some(msg::SEARCH_APPS.get()));
        ui.rebuild_picker();
        ui.activate.set_label(msg::ACTIVATE.get());
        ui.import.set_label(msg::IMPORT.get());
        ui.export.set_label(msg::EXPORT.get());
        ui.export_draft.set_label(msg::EXPORT_DRAFT.get());
        ui.scan.set_label(msg::RESCAN.get());
        ui.diagnostic.set_label(msg::DIAGNOSTICS.get());
        ui.message.set_text("");
        ui.scanned_profiles = None;
        if ui.has("language") {
            let session = ui.session();
            ui.send(Command::RefreshLanguage { session });
        }
        ui.refresh();
    });
    connect(&apply_fps, &ui, |ui| {
        if let Ok(previous) = serde_json::from_value(ui.state["fps"].clone())
            && let Some(command) = ui.frame_rate.command(ui.session(), previous)
        {
            ui.send(command);
        }
    });
    connect(&scan, &ui, Ui::scan_apps);
    connect(&open, &ui, |ui| {
        if !ui.launching {
            ui.launching = true;
            let outgoing = ui.emit.clone();
            let package = ui.package().to_owned();
            thread::spawn(move || {
                let _ = outgoing.send(Event::Launch(discovery::open_app(&package)));
            });
        }
    });
    connect(&diagnostic, &ui, |ui| ui.send(Command::GetDiagnostics));
    transfer_dialog(&ui, &import, true, false);
    transfer_dialog(&ui, &export, false, false);
    transfer_dialog(&ui, &draft, false, true);

    thread::spawn(move || {
        let _ = emit.send(detect());
    });
    ui.borrow_mut().send(Command::GetState);
    ui.borrow().refresh();
    let closed = Rc::new(Cell::new(false));
    let closing = closed.clone();
    window.connect_close_request(move |_| {
        closing.set(true);
        glib::Propagation::Proceed
    });
    let mut retries = 0;
    glib::timeout_add_local(Duration::from_millis(250), move || {
        if closed.get() {
            return glib::ControlFlow::Break;
        }
        let mut ui = ui.borrow_mut();
        while let Ok(event) = events.try_recv() {
            match event {
                Event::Response(command, result) => ui.response(command, result),
                Event::Detect(presence, apps, stock) => {
                    ui.presence = Some(presence);
                    ui.installed = apps;
                    ui.stock_presenter = stock;
                    ui.scanning = false;
                    ui.sync_apps();
                }
                Event::Launch(result) => {
                    ui.launching = false;
                    ui.scan_apps();
                    ui.message.set_text(result.err().unwrap_or_else(|| {
                        if ui.package() != GAME_PACKAGE {
                            msg::APP_GO.get()
                        } else if ui.session() != 0 {
                            msg::GO_TO_STARR.get()
                        } else {
                            msg::GO_TO_GAME.get()
                        }
                    }));
                }
                Event::Transfer { imported, result } => {
                    ui.transferring = false;
                    ui.message.set_text(&match result {
                        Err(error) => error,
                        Ok(()) if imported => msg::IMPORTED.get().into(),
                        Ok(()) => msg::EXPORTED.get().into(),
                    });
                }
            }
        }
        if matches!(ui.presence, Some(Presence::Error | Presence::Catalog))
            && !ui.scanning
            && retries < 120
        {
            retries += 1;
            if retries % 12 == 0 {
                ui.scan_apps();
            }
        } else if matches!(ui.presence, Some(Presence::Available | Presence::Absent)) {
            retries = 0;
        }
        ui.refresh();
        if !ui.polling && !ui.busy {
            if ui.has("profiles_v2") && ui.scanned_profiles != Some((ui.session(), ui.revision())) {
                ui.send(Command::ListProfiles { cursor: 0 });
            } else {
                ui.send(Command::GetState);
            }
        }
        glib::ControlFlow::Continue
    });
    window.present();
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build);
    app.run()
}
