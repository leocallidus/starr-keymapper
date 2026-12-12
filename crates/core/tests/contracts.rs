use starr_core::{
    control::{self, Command, LIMIT, Request},
    geometry::{Canvas, FULL, Reference, evdev_to_xkb, gtk_to_evdev},
    mapper::{Contact, Edge, Mapper, Output, Role, Route, Target},
    profile::{Action, Binding, Kind, Physical, Profile},
};

struct Harness {
    mapper: Mapper,
    target: Target,
    profile: Profile,
    out: Vec<Output>,
}

impl Harness {
    fn new() -> Self {
        let target = Target {
            route: Route {
                session: 1,
                object: 2,
                task: 3,
                display: 0,
                incarnation: 4,
                geometry: 5,
                transport: 6,
            },
            canvas: Canvas {
                origin: [0.0, 0.0],
                size: [1920.0, 1080.0],
            },
        };
        let mut mapper = Mapper::default();
        mapper.set_target(Some(target), &mut Vec::new());
        Self {
            mapper,
            target,
            profile: Profile::default(),
            out: Vec::new(),
        }
    }

    fn key(&mut self, code: u16, edge: Edge, ms: u64) -> bool {
        self.mapper.button(
            Physical(code),
            edge,
            ms * 1_000_000,
            false,
            false,
            &self.profile,
            &mut self.out,
        )
    }

    fn point(&mut self, p: Option<[f64; 2]>) {
        self.mapper.cursor(p, &self.profile, &mut self.out);
    }

    fn tick(&mut self, ms: u64) {
        self.mapper.tick(ms * 1_000_000, &mut self.out);
    }

    fn output(&mut self) -> Vec<Contact> {
        self.out.drain(..).map(|event| event.contact).collect()
    }
}

#[test]
fn legacy_aim_stays_cancelled_after_a_small_downward_overshoot() {
    let mut h = Harness::new();
    h.point(Some([960., 310.]));
    assert!(h.key(273, Edge::Press, 0));
    assert!(h.mapper.has_contacts());
    h.output();
    h.point(Some([960., 503.]));
    h.point(Some([966., 595.]));
    h.key(273, Edge::Release, 100);
    assert_eq!(h.output(), [Contact::Cancel]);
}

#[test]
fn axes_diagonals_and_opposites_keep_a_single_contact() {
    for (keys, directions) in [
        (vec![17], [0.0, -1.0]),
        (vec![30], [-1.0, 0.0]),
        (vec![31], [0.0, 1.0]),
        (vec![32], [1.0, 0.0]),
        (vec![17, 30], [-1.0, -1.0]),
        (vec![17, 32], [1.0, -1.0]),
        (vec![31, 30], [-1.0, 1.0]),
        (vec![31, 32], [1.0, 1.0]),
    ] {
        let mut h = Harness::new();
        for code in &keys {
            assert!(h.key(*code, Edge::Press, 0));
        }
        let output = h.output();
        assert_eq!(
            output
                .iter()
                .filter(|e| matches!(e, Contact::Down(..)))
                .count(),
            1
        );
        let Contact::Move(Role::Movement, last) = *output.last().unwrap() else {
            panic!("{output:?}")
        };
        let center = h.target.canvas.position(h.profile.geometry.movement_center);
        let x = last[0] - center[0];
        let y = last[1] - center[1];
        assert!((x.hypot(y) - 108.0).abs() < 1e-10);
        assert_eq!(
            [
                x.signum() * f64::from(x != 0.0),
                y.signum() * f64::from(y != 0.0)
            ],
            directions
        );
        for code in keys {
            h.key(code, Edge::Release, 1);
        }
        assert!(matches!(
            h.output().last(),
            Some(Contact::Up(Role::Movement, _))
        ));
    }
    for (a, b) in [(17, 31), (30, 32)] {
        let mut h = Harness::new();
        h.key(a, Edge::Press, 0);
        h.key(b, Edge::Press, 0);
        assert!(matches!(
            h.output().last(),
            Some(Contact::Up(Role::Movement, _))
        ));
        h.key(a, Edge::Release, 1);
        assert!(matches!(h.output()[0], Contact::Down(Role::Movement, _)));
    }
    let mut h = Harness::new();
    for code in [17, 30, 32] {
        h.key(code, Edge::Press, 0);
    }
    let output = h.output();
    assert_eq!(output.len(), 4);
    assert_eq!(output[1], output[3]);
    h.key(32, Edge::Release, 1);
    assert_eq!(h.output(), [output[2]]);
}

#[test]
fn quick_impulse_deadline_repeats_and_no_backlog() {
    let mut h = Harness::new();
    h.key(17, Edge::Press, 0);
    h.output();
    h.key(57, Edge::Press, 2);
    h.key(57, Edge::Repeat, 3);
    h.point(Some([1300.0, 500.0]));
    h.key(273, Edge::Press, 4);
    h.tick(36);
    assert!(matches!(
        h.output().as_slice(),
        [Contact::Down(Role::Attack, _)]
    ));
    h.tick(37);
    h.tick(2000);
    h.key(273, Edge::Release, 2001);
    h.key(57, Edge::Release, 2001);
    assert!(matches!(
        h.output().as_slice(),
        [Contact::Up(Role::Attack, _)]
    ));
    for n in 0..8 {
        let t = 2100 + 125 * n;
        h.key(57, Edge::Press, t);
        h.key(57, Edge::Release, t + 3);
        h.tick(t + 35);
    }
    assert_eq!(h.output().len(), 16);
    assert!(h.mapper.has_contacts());
}

#[test]
fn aim_directions_and_terminal_position() {
    for direction in [
        [1., 0.],
        [1., 1.],
        [0., 1.],
        [-1., 1.],
        [-1., 0.],
        [-1., -1.],
        [0., -1.],
        [1., -1.],
    ] {
        let mut h = Harness::new();
        let [x, y] = direction;
        h.point(Some([960.0 + 140.0 * x, 540.0 + 140.0 * y]));
        h.key(273, Edge::Press, 0);
        h.key(17, Edge::Press, 0);
        h.key(57, Edge::Press, 0);
        h.output();
        h.point(Some([960.0 + 150.0 * x, 540.0 + 150.0 * y]));
        h.key(273, Edge::Release, 0);
        let out = h.output();
        let Contact::Move(Role::Attack, p) = out[0] else {
            panic!("{out:?}");
        };
        let center = h.target.canvas.position(h.profile.geometry.attack_center);
        // The legacy profile has its origin 24 px above the middle of the
        // projected ground plane. Compare the displayed line to the cursor.
        let screen_y = (p[1] - center[1]) * 1.083 * (1.0 - 0.19 * 24.0 / 1080.0);
        assert!(((p[0] - center[0]) * y - screen_y * x).abs() < 0.8);
        assert!((p[0] - center[0]) * x + (p[1] - center[1]) * y > 0.0);
        assert_eq!(
            out,
            [
                Contact::Move(Role::Attack, p),
                Contact::Move(Role::Attack, p),
                Contact::Up(Role::Attack, p)
            ]
        );
        assert!(h.mapper.has_contacts());
    }
}

#[test]
fn cancellation_and_route_retirement_preserve_only_permitted_movement() {
    for (cancel, recover) in [
        ("tab", true),
        ("neutral", true),
        ("bottom", true),
        ("outside", false),
        ("focus", false),
        ("geometry", false),
        ("transport", false),
        ("seat", false),
    ] {
        let mut h = Harness::new();
        h.point(Some([960.0, 540.0]));
        h.key(273, Edge::Press, 0);
        h.key(273, Edge::Release, 0);
        assert!(h.output().is_empty());
        h.point(Some([1300.0, 500.0]));
        h.key(17, Edge::Press, 1);
        h.key(273, Edge::Press, 1);
        h.output();
        match cancel {
            "tab" => {
                h.key(15, Edge::Press, 2);
            }
            "neutral" => h.point(Some([960.0, 540.0])),
            "bottom" => h.point(Some([960.0, 1079.0])),
            "outside" => h.point(None),
            "geometry" => {
                let mut target = h.target;
                target.route.geometry += 1;
                h.mapper.set_target(Some(target), &mut h.out);
            }
            "transport" => {
                let mut target = h.target;
                target.route.transport += 1;
                h.mapper.set_target(Some(target), &mut h.out);
            }
            _ => h.mapper.set_target(None, &mut h.out),
        }
        assert_eq!(h.out[0].route, h.target.route);
        let out = h.output();
        assert_eq!(out.len(), if recover { 3 } else { 1 }, "{cancel}");
        assert_eq!(out[0], Contact::Cancel);
        h.key(273, Edge::Release, 3);
        h.tick(1000);
        assert!(h.output().is_empty());
    }
}

#[test]
fn native_pairs_and_keyboard_enter_do_not_start_a_gesture() {
    let mut h = Harness::new();
    h.mapper.set_target(None, &mut h.out);
    assert!(!h.key(17, Edge::Press, 0));
    h.mapper.set_target(Some(h.target), &mut h.out);
    assert!(!h.key(17, Edge::Repeat, 10));
    assert!(!h.key(17, Edge::Release, 20));
    h.mapper.keyboard_enter([Physical(17)]);
    assert!(h.key(17, Edge::Repeat, 30));
    assert!(h.key(17, Edge::Release, 40));
    assert!(h.output().is_empty());
    assert!(h.key(17, Edge::Press, 50));
    assert!(h.mapper.has_contacts());
    h.mapper.set_target(None, &mut h.out);
    assert!(h.key(17, Edge::Release, 60));
    assert_eq!(h.output().last(), Some(&Contact::Cancel));
}

#[test]
fn geometry_crop_scale_limits_and_physical_codes() {
    let full = Reference {
        display: [1920, 1080],
        crop: FULL,
    };
    assert!(full.canvas([2016, 1080]).is_some());
    assert!(full.canvas([2017, 1080]).is_none());
    assert!(full.canvas([720, 1280]).is_none());
    let crop = Reference {
        display: [1920, 1080],
        crop: Canvas {
            origin: [0.05, 0.10],
            size: [0.90, 0.80],
        },
    };
    let canvas = crop.canvas([1920, 1080]).unwrap();
    let point = canvas.position([0.25, 0.75]);
    assert_eq!(point, [528.0, 756.0]);
    assert_eq!(canvas.normalize(point), Some([0.25, 0.75]));
    assert!(crop.canvas([1280, 720]).is_none());
    assert!(canvas.normalize([50.0, 20.0]).is_none());
    for (evdev, xkb) in [(17, 25), (30, 38), (31, 39), (32, 40)] {
        assert_eq!(evdev_to_xkb(evdev), xkb);
        assert_eq!(gtk_to_evdev(xkb), Some(evdev));
    }
}

#[test]
fn persisted_profile_validation_and_bounded_control() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profile.json");
    let mut p = Profile::default();
    assert!(control::load_profile(&path).unwrap().is_none());
    control::save_profile(&path, &p).unwrap();
    let binding = Binding::from_physical(Kind::Key, Physical(32)).unwrap();
    assert!(
        p.bindings
            .set(Action::Left, binding)
            .unwrap_err()
            .contains(Action::Right.title())
    );
    assert!(Binding::from_physical(Kind::Key, Physical(66)).is_none());
    p.geometry.movement_center = [0.001, 0.5];
    assert!(control::save_profile(&path, &p).is_err());
    assert_eq!(
        control::load_profile(&path).unwrap(),
        Some(Profile::default())
    );
    std::fs::write(&path, b"broken json").unwrap();
    assert!(control::load_profile(&path).is_err());
    assert!(
        control::save_profile(&dir.path().join("profile.json/nested"), &Profile::default())
            .is_err()
    );
    let mut reader = std::io::Cursor::new(vec![b'x'; LIMIT + 1]);
    assert!(control::read_line(&mut reader).is_err());
    let req = Request {
        version: 1,
        request_id: 4,
        command: Command::BeginEdit { session: 2 },
    };
    let serialized = serde_json::to_string(&req).unwrap();
    assert!(matches!(
        serde_json::from_str::<Request>(&serialized)
            .unwrap()
            .command,
        Command::BeginEdit { session: 2 }
    ));
}
