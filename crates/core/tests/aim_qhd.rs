use starr_core::{
    aim::displacement,
    geometry::{Canvas, FULL, Reference},
    mapper::{Contact, Edge, Route, Target},
    multi::MultiMapper,
    profile::Physical,
    profiles::{DEFAULT_HOLD_MS, Layout},
    ring,
};

const CANVAS: Canvas = Canvas {
    origin: [0., 0.],
    size: [2560., 1440.],
};

#[test]
fn measured_training_guides_and_throw_distance() {
    // Measured horizontal distances at 40, 60 and 100 px of travel, and
    // the centre of a diagonal landing circle. Allow one stick pixel.
    for (cursor, expected) in [
        ([1150., 752.], [-40., 0.]),
        ([1013., 752.], [-60., 0.]),
        ([740., 752.], [-100., 0.]),
        ([1048., 501.], [-50., -50.]),
    ] {
        let [x, y] = displacement(CANVAS, [1280., 752.], cursor, 0.1, 1.).unwrap();
        assert!(
            (x - expected[0]).hypot(y - expected[1]) <= 1.,
            "{cursor:?} -> {x}, {y}"
        );
    }

    // Observed slopes for 1:1 drags at the centre, right and lower edge.
    for (player, slope) in [
        ([1280., 752.], 1.08334),
        ([1849., 752.], 0.99974),
        ([1865., 1009.], 1.03344),
    ] {
        let cursor = [player[0] - 400., player[1] - 400. * slope];
        let [x, y] = displacement(CANVAS, player, cursor, 0.1, 1.).unwrap();
        assert!(x < 0. && (x - y).abs() <= 1.);
    }
}

#[test]
fn cropped_and_scaled_aim_respects_both_limits() {
    let c = Canvas {
        origin: [72., 34.],
        size: [1580., 832.],
    };
    let origin = c.position([0.6, 0.4]);
    for radius in [0.012, 0.045, 0.07, 0.1] {
        assert!(displacement(c, origin, [origin[0] + 12., origin[1]], radius, 1.).is_none());
        for i in 0..360 {
            let (s, k) = (i as f64).to_radians().sin_cos();
            let [x, y] = displacement(
                c,
                origin,
                [origin[0] + 300. * k, origin[1] + 300. * s],
                radius,
                4.,
            )
            .unwrap();
            assert!(x.hypot(y) <= radius * c.short());
            assert!(x * k + y * s > 0.);
        }
    }
}

#[test]
fn moving_player_reprojects_each_held_aim_without_moving_the_cursor() {
    let layout = Layout::smart(Some(Reference {
        display: [2560, 1440],
        crop: FULL,
    }));
    layout.validate().unwrap();
    let target = Target {
        canvas: layout.canvas([2560, 1440]).unwrap(),
        route: Route {
            session: 1,
            object: 2,
            task: 3,
            display: 0,
            incarnation: 4,
            geometry: 5,
            transport: 6,
        },
    };
    for (key, center) in [
        (273, [2390., 1240.]),
        (18, [2296., 1290.]),
        (33, [2380., 1370.]),
    ] {
        let mut m = MultiMapper::default();
        let mut out = Vec::new();
        m.install(&layout, &mut out);
        m.set_target(Some(target), &mut out);
        m.set_player(Some([1280., 752.]), &mut out);
        m.cursor(Some([1480., 480.]), &mut out);
        m.button(Physical(key), Edge::Press, 0, false, false, &mut out);
        if key == 33 {
            assert!(out.is_empty());
        }
        let now = u64::from(DEFAULT_HOLD_MS) * 1_000_000;
        m.tick(now, &mut out);
        assert!(matches!(out[0].contact, Contact::Down(_,p) if p==center));
        assert!(matches!(out[1].contact,Contact::Move(_,p) if p[0]>center[0]));
        m.set_player(Some([1715., 752.]), &mut out);
        let Contact::Move(role, end) = out[2].contact else {
            panic!()
        };
        assert!(end[0] < center[0] && end[1] < center[1]);
        m.button(
            Physical(key),
            Edge::Release,
            now + 1,
            false,
            false,
            &mut out,
        );
        assert_eq!(out[3].contact, Contact::Move(role, end));
        assert_eq!(out[4].contact, Contact::Up(role, end));
        m.set_target(None, &mut out);
        assert_eq!(m.player(), None);
    }
}

#[test]
fn partially_occluded_ring_and_health_bar_are_distinguishable() {
    let mut scratch = vec![];
    for previous in [None, Some([1285., 748.])] {
        for visible in [false, true] {
            let found = ring::locate(
                CANVAS,
                previous,
                |y, left, row| {
                    for (i, pixel) in row.iter_mut().enumerate() {
                        let x = (left + i) as f64 - 1280.;
                        let dy = y as f64 - 752.;
                        let arc =
                            (x.hypot(dy * 1.24) - 81.).abs() < 4. && !(x < 0. && dy.abs() < 30.);
                        let bar = dy < -160. && dy > -186. && x.abs() < 75.;
                        *pixel = if bar || (visible && arc) {
                            u32::from_le_bytes([72, 224, 52, 255])
                        } else {
                            0
                        };
                    }
                },
                &mut scratch,
            );
            if visible {
                let [x, y] = found.unwrap();
                assert!((x - 1280.).hypot(y - 752.) < 3.);
            } else {
                assert!(found.is_none());
            }
        }
    }
}

#[test]
fn fast_motion_keeps_only_the_latest_sample_and_prioritizes_vertical_changes() {
    let mut queue = starr_core::aim::Motion::default();
    queue.push([10., 0.], 0, false);
    assert_eq!(queue.take_due(0), Some([10., 0.]));
    for i in 1..=999 {
        assert_eq!(queue.push([10., i as f64], i * 1000, false), i > 1);
        assert!(queue.take_due(i * 1000).is_none());
    }
    assert_eq!(queue.take_due(1_000_000), Some([10., 999.]));
    assert_eq!(queue.deadline(), None);
    queue.push([40., 999.], 1_000_001, false);
    assert_eq!(queue.deadline(), Some(3_500_000));
    queue.push([40., 100.], 1_800_000, false);
    assert_eq!(queue.take_due(2_000_000), Some([40., 100.]));
    assert_eq!(queue.take_due(3_500_000), None);
}

#[test]
fn crossing_center_keeps_the_gesture_but_stopping_does_not_defer_cancel_forever() {
    let mut queue = starr_core::aim::Motion::default();
    let center = [1280., 752.];
    queue.push(center, 0, true);
    queue.push(center, 8_000_000, true);
    assert_eq!(queue.deadline(), Some(9_000_000));
    assert_eq!(queue.take_due(9_000_000), Some(center));
    queue.push(center, 10_000_000, true);
    let above = [1280., 739.];
    assert!(!starr_core::aim::neutral(CANVAS, center, above));
    queue.push(above, 11_000_000, false);
    assert_eq!(queue.take_due(11_000_000), Some(above));
    assert_eq!(queue.deadline(), None);
}

#[test]
fn held_attack_aims_resume_after_neutral_and_side_exit_but_not_tab_or_focus_loss() {
    let target = Target {
        canvas: CANVAS,
        route: Route {
            session: 1,
            object: 2,
            task: 3,
            display: 4,
            incarnation: 5,
            geometry: 6,
            transport: 7,
        },
    };
    for key in [273, 18] {
        let mut m = MultiMapper::default();
        let mut out = vec![];
        m.install(&Layout::smart(None), &mut out);
        m.set_target(Some(target), &mut out);
        m.cursor(Some([1280., 420.]), &mut out);
        m.button(Physical(key), Edge::Press, 0, false, false, &mut out);
        let now = u64::from(DEFAULT_HOLD_MS) * 1_000_000;
        m.tick(now, &mut out);
        let Contact::Down(role, center) = out[0].contact else {
            panic!("expected an active aim");
        };
        for point in [
            Some([1280., 752.]),
            None,
            Some([2640., 752.]),
            Some([1280., -80.]),
        ] {
            out.clear();
            m.cursor(point, &mut out);
            assert_eq!(out.len(), 1);
            assert_eq!(out[0].contact, Contact::Cancel);
            assert_eq!(m.contacts(), 0);
            out.clear();
            m.cursor(Some([1280., 1120.]), &mut out);
            assert_eq!(out[0].contact, Contact::Down(role, center));
            assert!(matches!(out[1].contact, Contact::Move(..)));
            assert_eq!(m.contacts(), 1);
        }
        m.button(Physical(15), Edge::Press, now + 1, false, false, &mut out);
        out.clear();
        m.cursor(Some([1280., 412.]), &mut out);
        m.button(
            Physical(key),
            Edge::Release,
            now + 2,
            false,
            false,
            &mut out,
        );
        assert!(out.is_empty());
        m.button(Physical(key), Edge::Press, now + 3, false, false, &mut out);
        m.tick(now * 2 + 3, &mut out);
        assert_eq!(m.contacts(), 1);
        m.cursor(None, &mut out);
        m.set_target(None, &mut out);
        m.set_target(Some(target), &mut out);
        out.clear();
        m.cursor(Some([1280., 412.]), &mut out);
        m.button(
            Physical(key),
            Edge::Release,
            now * 2 + 4,
            false,
            false,
            &mut out,
        );
        assert!(out.is_empty());
    }
}

#[test]
fn returning_through_center_preserves_wasd_and_only_commits_the_final_aim() {
    let target = Target {
        canvas: CANVAS,
        route: Route {
            session: 1,
            object: 2,
            task: 3,
            display: 4,
            incarnation: 5,
            geometry: 6,
            transport: 7,
        },
    };
    let mut m = MultiMapper::default();
    let mut out = vec![];
    m.install(&Layout::smart(None), &mut out);
    m.set_target(Some(target), &mut out);
    m.cursor(Some([1280., 400.]), &mut out);
    m.button(Physical(17), Edge::Press, 0, false, false, &mut out);
    m.button(Physical(273), Edge::Press, 1, false, false, &mut out);
    for _ in 0..4 {
        assert_eq!(m.contacts(), 2);
        m.cursor(Some([1280., 752.]), &mut out);
        assert_eq!(m.contacts(), 1);
        m.cursor(Some([1280., 1420.]), &mut out);
        m.cursor(Some([1280., 28.]), &mut out);
    }
    assert_eq!(
        out.iter().filter(|e| e.contact == Contact::Cancel).count(),
        4
    );
    assert!(!out.iter().any(|e| matches!(e.contact, Contact::Up(..))));
    m.button(Physical(273), Edge::Release, 2, false, false, &mut out);
    assert_eq!(m.contacts(), 1);
    assert!(matches!(out.last().unwrap().contact,Contact::Up(_,p) if p[1]<1240.));
    m.button(Physical(17), Edge::Release, 3, false, false, &mut out);
    assert_eq!(m.contacts(), 0);
}

#[test]
fn gadget_neutral_cancel_stays_cancelled_until_a_fresh_hold() {
    let target = Target {
        canvas: CANVAS,
        route: Route {
            session: 1,
            object: 2,
            task: 3,
            display: 4,
            incarnation: 5,
            geometry: 6,
            transport: 7,
        },
    };
    let now = u64::from(DEFAULT_HOLD_MS) * 1_000_000;
    for point in [
        Some([1280., 752.]),
        None,
        Some([2640., 752.]),
        Some([1280., -80.]),
    ] {
        let mut m = MultiMapper::default();
        let mut out = vec![];
        m.install(&Layout::smart(None), &mut out);
        m.set_target(Some(target), &mut out);
        m.cursor(Some([1280., 420.]), &mut out);
        m.button(Physical(33), Edge::Press, 0, false, false, &mut out);
        m.tick(now, &mut out);
        let Contact::Down(role, center) = out[0].contact else {
            panic!("expected an active gadget aim");
        };
        out.clear();
        m.cursor(point, &mut out);
        assert_eq!(
            out.iter().map(|o| o.contact).collect::<Vec<_>>(),
            [Contact::Recenter(role, center), Contact::Cancel]
        );
        assert_eq!(m.contacts(), 0);
        assert!(!m.aiming());
        out.clear();
        // Moving away and releasing F must neither resume nor confirm the
        // cancelled gadget.
        m.cursor(Some([1280., 1120.]), &mut out);
        assert!(out.is_empty(), "{out:?}");
        assert_eq!(m.contacts(), 0);
        assert!(!m.aiming());
        m.button(Physical(33), Edge::Release, now + 1, false, false, &mut out);
        assert!(out.is_empty(), "{out:?}");
        // A new press after releasing F starts a fresh gadget aim.
        m.cursor(Some([1280., 420.]), &mut out);
        m.button(Physical(33), Edge::Press, now + 2, false, false, &mut out);
        m.tick(now * 2 + 2, &mut out);
        assert_eq!(m.contacts(), 1);
        assert!(matches!(out.first().unwrap().contact, Contact::Down(..)));
    }
}
