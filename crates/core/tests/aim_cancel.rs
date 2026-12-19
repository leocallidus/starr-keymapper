use starr_core::{
    geometry::{Canvas, rescale_point},
    mapper::{Contact, Edge, Output, Role, Route, Target},
    multi::MultiMapper,
    profile::Physical,
    profiles::{DEFAULT_HOLD_MS, Layout, Store},
};

const HOLD: u64 = DEFAULT_HOLD_MS as u64 * 1_000_000;
const RIGHT: Physical = Physical(273);
const SUPER: Physical = Physical(18);
const GADGET: Physical = Physical(33);
const W: Physical = Physical(17);

fn target(canvas: Canvas) -> Target {
    Target {
        canvas,
        route: Route {
            session: 1,
            object: 2,
            task: 3,
            display: 0,
            incarnation: 4,
            geometry: 5,
            transport: 6,
        },
    }
}

fn start(layout: &Layout, canvas: Canvas, key: Physical, movement: bool) -> MultiMapper {
    let mut m = MultiMapper::default();
    let mut out = vec![];
    m.install(layout, &mut out);
    m.set_target(Some(target(canvas)), &mut out);
    m.cursor(Some(canvas.position([0.6, 0.3])), &mut out);
    if movement {
        assert!(m.button(W, Edge::Press, 0, false, false, &mut out));
    }
    assert!(m.button(key, Edge::Press, 1, false, false, &mut out));
    m.tick(HOLD + 1, &mut out);
    assert_eq!(m.contacts(), 1 + usize::from(movement));
    m
}

fn release(m: &mut MultiMapper, key: Physical, out: &mut Vec<Output>) {
    assert!(m.button(key, Edge::Release, HOLD + 2, false, false, out));
}

const QHD: Canvas = Canvas {
    origin: [0., 0.],
    size: [2560., 1440.],
};

fn assert_cancel(out: &[Output], key: Physical, canvas: Canvas, slot: Role) {
    let events: Vec<_> = out.iter().map(|o| o.contact).collect();
    if key == GADGET {
        let layout = Layout::smart(None);
        let gadget = layout
            .elements
            .iter()
            .find(|e| matches!(e.shape, starr_core::profiles::Shape::TapAim { .. }))
            .unwrap();
        let center = canvas.position(gadget.shape.point());
        assert_eq!(events, [Contact::Recenter(slot, center), Contact::Cancel]);
    } else {
        assert_eq!(events, [Contact::Cancel], "{key:?}");
    }
}

#[test]
fn a_small_downward_overshoot_does_not_restart_the_aim() {
    // Sampled from a 1440p recording. The player is left of the profile
    // origin and the pointer keeps moving down after crossing the centre.
    let player = [1205., 752.];
    for key in [RIGHT, SUPER, GADGET] {
        let mut m = start(&Layout::smart(None), QHD, key, false);
        m.set_player(Some(player), &mut vec![]);
        let mut out = vec![];
        for p in [
            [1199., 711.],
            [1201., 739.],
            [1202., 747.],
            [1203., 755.],
            [1207., 772.],
            [1215., 791.],
            [1218., 801.],
            [1220., 824.],
            [1217., 774.],
        ] {
            m.cursor(Some(p), &mut out);
        }
        release(&mut m, key, &mut out);
        assert_cancel(&out, key, QHD, Role::Movement);
    }
}

#[test]
fn gadget_crosses_the_ring_both_ways_and_commits_only_the_last_direction() {
    let mut m = start(&Layout::smart(None), QHD, GADGET, false);
    let mut out = vec![];
    for dy in [360., -360., 360.] {
        m.cursor(Some([1280., 752.]), &mut out);
        assert_cancel(&out, GADGET, QHD, Role::Movement);
        assert_eq!(m.deadline(), None);
        out.clear();
        m.cursor(Some([1280., 752. + dy]), &mut out);
        let [down, moved] = out.as_slice() else {
            panic!("expected the held gadget to resume, got {out:?}");
        };
        let Contact::Down(role, center) = down.contact else {
            panic!()
        };
        assert!(matches!(moved.contact, Contact::Move(id, p)
            if id == role && p[0] == center[0] && (p[1] - center[1]) * dy > 0.));
        out.clear();
    }
    m.cursor(Some([1400., 1200.]), &mut out);
    let Contact::Move(role, end) = out[0].contact else {
        panic!()
    };
    release(&mut m, GADGET, &mut out);
    assert_eq!(out.last().unwrap().contact, Contact::Up(role, end));
    assert!(!m.has_contacts());
}

#[test]
fn cancelling_while_the_gadget_is_centred_prevents_any_later_resume() {
    let check = |cancel: fn(&mut MultiMapper, &mut Vec<Output>)| {
        let mut m = start(&Layout::smart(None), QHD, GADGET, false);
        let mut out = vec![];
        m.cursor(Some([1280., 752.]), &mut out);
        assert_cancel(&out, GADGET, QHD, Role::Movement);
        assert!(m.aiming());
        out.clear();
        cancel(&mut m, &mut out);
        assert!(!m.aiming());
        m.cursor(Some([1280., 1100.]), &mut out);
        if m.seen(GADGET) {
            release(&mut m, GADGET, &mut out);
        }
        m.tick(4 * HOLD, &mut out);
        assert!(out.is_empty(), "{out:?}");
        assert!(!m.has_contacts());
    };
    check(|m, out| release(m, GADGET, out));
    check(|m, out| {
        m.button(
            starr_core::profile::TAB,
            Edge::Press,
            HOLD + 2,
            false,
            false,
            out,
        );
    });
    check(|m, out| m.cursor(Some([1280., 1439.]), out));
    check(|m, out| m.cursor(None, out));
    check(|m, out| {
        m.set_target(None, out);
        m.set_target(Some(target(QHD)), out);
    });
}

#[test]
fn cancelled_hold_survives_occlusion_and_small_overshoot_until_a_deliberate_drag() {
    for canvas in [
        QHD,
        Canvas {
            origin: [77., 36.],
            size: [1920., 1080.],
        },
    ] {
        let scale = canvas.short() / 1440.;
        let [x, y] = canvas.position([0.38, starr_core::aim::DEFAULT_ORIGIN[1]]);
        for key in [RIGHT, SUPER, GADGET] {
            let mut m = start(&Layout::smart(None), canvas, key, true);
            let mut out = vec![];
            m.set_player(Some([x, y]), &mut out);
            let entry = [x, y - 59. * scale];
            assert!(m.crossing_center(entry));
            m.cursor(Some(entry), &mut out);
            assert_eq!(m.contacts(), 1);
            out.clear();
            m.set_player(None, &mut out);
            m.cursor(Some([x, y + 77. * scale]), &mut out);
            m.set_player(Some([x + 160. * scale, y]), &mut out);
            m.set_player(None, &mut out);
            assert!(out.is_empty(), "{out:?}");
            m.cursor(Some([x, y + 113. * scale]), &mut out);
            assert_eq!(m.contacts(), 2);
            release(&mut m, key, &mut out);
            assert!(matches!(
                out.first().unwrap().contact,
                Contact::Down(Role::Attack, _)
            ));
            assert!(matches!(
                out.last().unwrap().contact,
                Contact::Up(Role::Attack, _)
            ));
            assert_eq!(m.contacts(), 1);
        }
    }
}

#[test]
fn hold_started_inside_the_ring_waits_but_a_fresh_aim_just_outside_works() {
    let mut m = MultiMapper::default();
    let mut out = vec![];
    m.install(&Layout::smart(None), &mut out);
    m.set_target(Some(target(QHD)), &mut out);
    m.cursor(Some([1353., 752.]), &mut out);
    m.button(GADGET, Edge::Press, 0, false, false, &mut out);
    m.tick(HOLD, &mut out);
    m.cursor(Some([1373., 752.]), &mut out);
    release(&mut m, GADGET, &mut out);
    assert!(out.is_empty(), "{out:?}");
    m.button(RIGHT, Edge::Press, HOLD + 3, false, false, &mut out);
    assert_eq!(m.contacts(), 1);
}

#[test]
fn moving_to_the_reacquired_player_keeps_both_holds_cancelled() {
    let mut m = start(&Layout::smart(None), QHD, RIGHT, false);
    let mut out = vec![];
    m.button(SUPER, Edge::Press, HOLD + 1, false, false, &mut out);
    assert_eq!(m.contacts(), 2);
    out.clear();
    m.cursor(Some([1280., 700.]), &mut out);
    m.sample(Some([997., 752.]), Some([962., 752.]), &mut out);
    m.set_player(None, &mut out);
    release(&mut m, RIGHT, &mut out);
    release(&mut m, SUPER, &mut out);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].contact, Contact::Cancel);
}

#[test]
fn linear_application_controls_keep_their_small_neutral_zone() {
    let store = Store::application("org.example.app");
    let mut m = start(store.active(), QHD, RIGHT, false);
    let mut out = vec![];
    let near = [1280., 750.];
    assert!(!m.crossing_center(near));
    m.cursor(Some([1280., 720.]), &mut out);
    assert_eq!(m.contacts(), 0);
    m.cursor(Some(near), &mut out);
    release(&mut m, RIGHT, &mut out);
    assert!(matches!(out.last().unwrap().contact, Contact::Up(..)));
}

#[test]
fn bottom_edge_cancels_every_aim_even_if_the_pointer_bounces_before_release() {
    for key in [RIGHT, SUPER, GADGET] {
        for x in [0.1, 0.5, 0.94] {
            let mut m = start(&Layout::smart(None), QHD, key, false);
            let mut out = vec![];
            m.cursor(Some([2560. * x, 1439.]), &mut out);
            assert_eq!(m.contacts(), 0, "key {key:?}, x {x}");
            assert_cancel(&out, key, QHD, Role::Movement);
            out.clear();
            m.cursor(Some([2560. * x, 1400.]), &mut out);
            m.set_player(Some([923., 700.]), &mut out);
            m.button(key, Edge::Repeat, HOLD + 1, false, false, &mut out);
            release(&mut m, key, &mut out);
            m.tick(4 * HOLD, &mut out);
            assert!(out.is_empty(), "{key:?} {out:?}");
            assert_eq!(m.contacts(), 0);
            m.button(key, Edge::Press, 5 * HOLD, false, false, &mut out);
            m.tick(6 * HOLD, &mut out);
            assert!(matches!(out.first().unwrap().contact, Contact::Down(..)));
        }
    }
}

#[test]
fn lower_edge_uses_the_cropped_canvas_and_restores_only_movement() {
    let canvas = Canvas {
        origin: [135., 78.],
        size: [1560., 840.],
    };
    for key in [RIGHT, SUPER, GADGET] {
        let mut m = start(&Layout::smart(None), canvas, key, true);
        let mut out = vec![];
        m.cursor(Some([711., 916.5]), &mut out);
        release(&mut m, key, &mut out);
        assert_eq!(m.contacts(), 1);
        let split = 1 + usize::from(key == GADGET);
        assert_cancel(&out[..split], key, canvas, Role::Attack);
        assert!(matches!(
            &out[split..],
            [
                Output {
                    contact: Contact::Down(Role::Movement, _),
                    ..
                },
                Output {
                    contact: Contact::Move(Role::Movement, _),
                    ..
                },
            ]
        ));
        release(&mut m, W, &mut out);
        assert_eq!(m.contacts(), 0);
        assert!(matches!(
            out.last().unwrap().contact,
            Contact::Up(Role::Movement, _)
        ));
    }
}

#[test]
fn ordinary_downward_aim_still_commits_above_the_edge() {
    for key in [RIGHT, SUPER, GADGET] {
        let mut m = start(&Layout::smart(None), QHD, key, false);
        let mut out = vec![];
        m.cursor(Some([1280., 1420.]), &mut out);
        release(&mut m, key, &mut out);
        assert!(!out.iter().any(|e| e.contact == Contact::Cancel));
        assert!(matches!(out.last().unwrap().contact, Contact::Up(_, p) if p[1] > 1240.));
    }
}

#[test]
fn fractional_wayland_scale_and_portrait_linear_aim_cancel_at_last_logical_row() {
    let app = Store::application("org.example.app");
    for size in [[540, 960], [1920, 1080]] {
        let canvas = app.active().canvas(size).unwrap();
        let logical = size.map(|n| n * 4 / 5);
        let mut m = start(app.active(), canvas, RIGHT, false);
        let mut out = vec![];
        let p = rescale_point([123., f64::from(logical[1] - 1)], logical, size);
        m.cursor(Some(p), &mut out);
        release(&mut m, RIGHT, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].contact, Contact::Cancel);
    }
}

#[test]
fn edge_has_priority_over_motion_coalescing_and_allows_overshoot() {
    for y in [1426., 1439.75, 1440., 1520.] {
        let mut m = start(&Layout::smart(None), QHD, RIGHT, false);
        assert!(m.can_coalesce_motion([1280., 1425.]));
        assert!(!m.can_coalesce_motion([1280., y]));
        let mut out = vec![];
        m.cursor(Some([1280., y]), &mut out);
        m.cursor(Some([1280., 1110.]), &mut out);
        release(&mut m, RIGHT, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].contact, Contact::Cancel);
    }
}

#[test]
fn cancelling_a_pending_hold_does_not_create_a_tap_or_stop_wasd() {
    let mut m = MultiMapper::default();
    let mut out = vec![];
    m.install(&Layout::smart(None), &mut out);
    m.set_target(Some(target(QHD)), &mut out);
    m.cursor(Some([1140., 550.]), &mut out);
    m.button(W, Edge::Press, 0, false, false, &mut out);
    m.button(GADGET, Edge::Press, 1, false, false, &mut out);
    assert_eq!(m.deadline(), Some(HOLD + 1));
    out.clear();
    m.cursor(Some([1100., 1439.]), &mut out);
    assert_eq!(m.deadline(), None);
    m.cursor(Some([1100., 940.]), &mut out);
    m.button(GADGET, Edge::Release, HOLD - 1, false, false, &mut out);
    m.tick(HOLD + 1, &mut out);
    assert_eq!(m.contacts(), 1);
    assert!(out.is_empty());
}

#[test]
fn two_aims_cancel_as_one_and_stay_retired_after_release() {
    let mut m = start(&Layout::smart(None), QHD, RIGHT, false);
    let mut out = vec![];
    m.button(SUPER, Edge::Press, HOLD + 1, false, false, &mut out);
    assert_eq!(m.contacts(), 2);
    out.clear();
    m.sample(Some([1200., 1439.]), Some([960., 752.]), &mut out);
    m.cursor(Some([1100., 750.]), &mut out);
    release(&mut m, RIGHT, &mut out);
    release(&mut m, SUPER, &mut out);
    assert_eq!(m.contacts(), 0);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].contact, Contact::Cancel);
}

#[test]
fn fresh_press_on_the_edge_waits_and_short_taps_still_work() {
    let mut m = MultiMapper::default();
    let mut out = vec![];
    m.install(&Layout::smart(None), &mut out);
    m.set_target(Some(target(QHD)), &mut out);
    m.cursor(Some([1190., 1439.]), &mut out);
    m.button(GADGET, Edge::Press, 0, false, false, &mut out);
    m.set_player(Some([986., 550.]), &mut out);
    m.button(GADGET, Edge::Release, 5, false, false, &mut out);
    m.tick(HOLD, &mut out);
    assert!(matches!(
        out.as_slice(),
        [
            Output {
                contact: Contact::Down(..),
                ..
            },
            Output {
                contact: Contact::Up(..),
                ..
            }
        ]
    ));
    out.clear();
    m.button(RIGHT, Edge::Press, HOLD, false, false, &mut out);
    m.set_player(Some([981., 551.]), &mut out);
    assert!(out.is_empty());
    m.cursor(Some([1190., 1300.]), &mut out);
    assert_eq!(m.contacts(), 1);
    release(&mut m, RIGHT, &mut out);
    assert!(matches!(out.last().unwrap().contact, Contact::Up(..)));
}
