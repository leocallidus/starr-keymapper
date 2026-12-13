use gtk::prelude::*;
use starr_core::{
    control::Command,
    fps::{Format, LIMITS, Limit, Settings},
    msg,
};

use super::label;

const FORMATS: [(Option<Format>, starr_core::i18n::Text); 5] = [
    (Some(Format::Both), msg::FPS_BOTH),
    (Some(Format::App), msg::FPS_APP),
    (Some(Format::Display), msg::FPS_DISPLAY),
    (Some(Format::Number), msg::FPS_NUMBER),
    (None, msg::FPS_HIDE),
];

pub struct Panel {
    pub row: gtk::Box,
    pub apply: gtk::Button,
    limit: gtk::DropDown,
    limits: gtk::StringList,
    counter: gtk::DropDown,
    formats: gtk::StringList,
    limit_title: gtk::Label,
    counter_title: gtk::Label,
    hint: gtk::Label,
}

impl Panel {
    pub fn new() -> Self {
        let row = gtk::Box::new(gtk::Orientation::Vertical, 8);
        row.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let limits = gtk::StringList::new(&[""]);
        for fps in LIMITS {
            limits.append(&format!("{fps} FPS"));
        }
        let formats = gtk::StringList::new(&[]);
        let field = |model: &gtk::StringList| {
            let column = gtk::Box::new(gtk::Orientation::Vertical, 6);
            let title = label("");
            title.add_css_class("heading");
            column.append(&title);
            let choice = gtk::DropDown::builder().model(model).build();
            choice.set_hexpand(true);
            column.append(&choice);
            controls.append(&column);
            (title, choice)
        };
        let (limit_title, limit) = field(&limits);
        let (counter_title, counter) = field(&formats);
        let apply = gtk::Button::with_label("");
        apply.set_valign(gtk::Align::End);
        controls.append(&apply);
        row.append(&controls);
        let hint = label("");
        hint.add_css_class("dim-label");
        row.append(&hint);
        let panel = Self {
            row,
            apply,
            limit,
            limits,
            counter,
            formats,
            limit_title,
            counter_title,
            hint,
        };
        panel.translate();
        panel
    }

    pub fn translate(&self) {
        let selected = (self.limit.selected(), self.counter.selected());
        self.limits.splice(0, 1, &[msg::FPS_AUTO.get()]);
        self.formats.splice(
            0,
            self.formats.n_items(),
            &FORMATS.map(|(_, name)| name.get()),
        );
        self.limit.set_selected(selected.0);
        self.counter
            .set_selected(selected.1.min(FORMATS.len() as u32 - 1));
        for (title, choice, name) in [
            (&self.limit_title, &self.limit, msg::FPS_LIMIT),
            (&self.counter_title, &self.counter, msg::FPS_COUNTER),
        ] {
            title.set_text(name.get());
            choice.update_property(&[gtk::accessible::Property::Label(name.get())]);
        }
        self.apply.set_label(msg::APPLY.get());
        self.hint.set_text(msg::FPS_HINT.get());
    }

    pub fn load(&self, settings: Settings) {
        let limit = LIMITS
            .iter()
            .position(|&n| Limit::try_from(n).ok() == settings.limit);
        self.limit.set_selected(limit.map_or(0, |i| i as u32 + 1));
        let format = settings.enabled.then_some(settings.format);
        if let Some(i) = FORMATS.iter().position(|(f, _)| *f == format) {
            self.counter.set_selected(i as u32);
        }
    }

    pub fn command(&self, session: u64, previous: Settings) -> Option<Command> {
        let limit = match self.limit.selected() {
            0 => None,
            index => Some(Limit::try_from(*LIMITS.get(index as usize - 1)?).ok()?),
        };
        let (format, _) = *FORMATS.get(self.counter.selected() as usize)?;
        Some(Command::SetFps {
            session,
            limit,
            format: format.unwrap_or(previous.format),
            enabled: format.is_some(),
        })
    }
}
