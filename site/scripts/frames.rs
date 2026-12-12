// Append to starr_overlay.rs in a disposable, prepared DroidLoom source tree.
// Export the native overlay without running a user service or capturing a desktop.
#[test]
fn export_manual_frames() {
    use super::starr_editor::{Command, Draft, FpsCommand};
    use starr_core::{i18n::Preference, profiles::Store};
    let path = std::env::var("STARR_FRAMES").unwrap();
    let font = FontArc::try_from_vec(fs::read(FONT).unwrap()).unwrap();
    for lang in ["ru", "en"] {
        let ru = lang == "ru";
        if ru { Preference::Ru } else { Preference::En }.apply();
        let size = [1120, 670];
        let mut store = Store::application("org.starrkeymapper.studio");
        for (i, p) in [[0.172, 0.68], [0.358, 0.64], [0.56, 0.69]]
            .iter()
            .enumerate()
        {
            *store.active_mut().elements[i].shape.point_mut() = *p;
        }
        let label = |b: &Binding| match b.code.as_str() {
            "KEY_SPACE" => if ru { "Пробел" } else { "Space" }.into(),
            "BTN_RIGHT" => if ru { "ПКМ" } else { "RMB" }.into(),
            code => code.trim_start_matches("KEY_").to_owned(),
        };
        let draw = |name: &str, frame: Frame| {
            let mut image = tiny_skia::Pixmap::new(size[0], size[1]).unwrap();
            frame.render(
                Scene {
                    pixels: image.as_mut(),
                    scale: 1.,
                    logical: size,
                },
                &font,
            );
            let data: Vec<u8> = image
                .pixels()
                .iter()
                .flat_map(|p| {
                    let c = p.demultiply();
                    [c.red(), c.green(), c.blue(), c.alpha()]
                })
                .collect();
            fs::write(format!("{path}/{lang}-{name}.rgba"), data).unwrap();
        };
        for (name, cmds) in [
            ("tap", vec![Command::Select(1)]),
            ("stick", vec![Command::Select(0)]),
            ("aim", vec![Command::Select(2)]),
            ("hold", vec![Command::Select(1), Command::SwitchTapAim]),
            ("canvas", vec![Command::Canvas]),
            ("profiles", vec![Command::Profiles]),
            ("fps", vec![Command::Fps(FpsCommand::Open)]),
            ("compact", vec![Command::ToggleList]),
            ("dock", vec![Command::Dock]),
            (
                "copy",
                vec![Command::Select(1), Command::Copy, Command::Paste],
            ),
        ] {
            let mut draft = Draft::new(&store);
            let mut clip = None;
            if name == "fps" {
                draft.fps = Some(FpsSettings::default());
            }
            for cmd in cmds {
                draft.command(cmd, &mut clip, Some([0.3, 0.4]), size, false);
            }
            draw(
                name,
                draft.frame(
                    size,
                    size,
                    false,
                    false,
                    true,
                    false,
                    Zoom::default(),
                    true,
                    label,
                ),
            );
        }
        draw(
            "hints",
            Frame::controls(
                store.active(),
                Draft::new(&store).canvas(size),
                (size, size),
                vec![],
                label,
            ),
        );
    }
}
