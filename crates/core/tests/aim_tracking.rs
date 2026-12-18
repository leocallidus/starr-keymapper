use starr_core::{
    aim::{self, DEFAULT_ORIGIN},
    geometry::{Canvas, FULL, Point, Reference},
    mapper::{Contact, Edge, Route, Target},
    multi::MultiMapper,
    profile::Physical,
    profiles::Layout,
    ring::Track,
};
use std::time::{Duration, Instant};
const QHD: Canvas = Canvas {
    origin: [0., 0.],
    size: [2560., 1440.],
};
const NORMAL: [u8; 4] = [72, 224, 52, 255];
const GRASS: [u8; 4] = [52, 193, 47, 255];

fn frame(
    track: &mut Track,
    canvas: Canvas,
    at: Instant,
    center: Point,
    ring: Option<[u8; 4]>,
    marker: bool,
) -> bool {
    let scale = canvas.short() / 1440.;
    track.observe(canvas, at, |row, left, out| {
        assert!(left >= canvas.origin[0] as usize && row >= canvas.origin[1] as usize);
        assert!(left + out.len() <= (canvas.origin[0] + canvas.size[0]) as usize);
        assert!(row < (canvas.origin[1] + canvas.size[1]) as usize);
        let dy = (row as f64 + 0.5 - center[1]) / scale;
        for (i, pixel) in out.iter_mut().enumerate() {
            let dx = (left as f64 + i as f64 + 0.5 - center[0]) / scale;
            let edge = (dx.hypot(dy * 1.24) - 81.).abs() < 4.5;
            let p = if marker && dx.abs() < 45. && (dy + 241.).abs() < 12. {
                [0, 255, 51, 255]
            } else if dx.abs() < 72. && (dy + 187.).abs() < 9. {
                NORMAL
            } else if edge && !(dx < 0. && dy.abs() < 22.) {
                ring.unwrap_or_default()
            } else {
                [0; 4]
            };
            *pixel = u32::from_le_bytes(p);
        }
    })
}
fn near(track: &Track, at: Instant, p: Point, limit: f64) {
    let found = track.position(at).expect("tracked position");
    assert!(
        (found[0] - p[0]).hypot(found[1] - p[1]) <= limit,
        "{found:?} vs {p:?}"
    );
}

#[test]
fn same_frame_acquisition_and_tracking_across_brush_at_both_resolutions() {
    for canvas in [
        QHD,
        Canvas {
            origin: [51., 32.],
            size: [1920., 1080.],
        },
    ] {
        let mut track = Track::default();
        let t = Instant::now();
        for (i, color) in [GRASS, NORMAL, [64, 208, 51, 255], GRASS, NORMAL]
            .into_iter()
            .enumerate()
        {
            let now = t + Duration::from_millis(i as u64 * 8);
            let p = canvas.position([0.38 + i as f64 * 0.002, DEFAULT_ORIGIN[1]]);
            assert!(frame(&mut track, canvas, now, p, Some(color), true));
            near(&track, now, p, 2.);
        }
    }
}

#[test]
fn calibrated_marker_tracks_a_moving_player_while_ring_is_occluded() {
    let mut track = Track::default();
    let t = Instant::now();
    let mut p = [995., 752.];
    assert!(
        !frame(&mut track, QHD, t, p, None, true),
        "marker alone cannot acquire a player"
    );
    assert!(frame(
        &mut track,
        QHD,
        t + Duration::from_millis(55),
        p,
        Some(NORMAL),
        true
    ));
    for i in 1..=28 {
        let at = t + Duration::from_millis(55 + 8 * i);
        p[0] += 3.;
        assert!(frame(&mut track, QHD, at, p, None, true));
        near(&track, at, p, 2.);
    }
    let at = t + Duration::from_millis(290);
    assert!(frame(&mut track, QHD, at, p, Some(GRASS), true));
    near(&track, at, p, 1.);
}

#[test]
fn transient_loss_and_one_distant_fit_cannot_reset_an_aim_to_the_screen_center() {
    let t = Instant::now();
    let mut track = Track::default();
    let p = [975., 752.];
    let other = [1280., 752.];
    assert!(frame(&mut track, QHD, t, p, Some(NORMAL), true));
    let gap = t + Duration::from_millis(180);
    assert!(!frame(&mut track, QHD, gap, p, None, false));
    near(&track, gap, p, 1.);
    let bad = gap + Duration::from_millis(54);
    assert!(!frame(&mut track, QHD, bad, other, Some(NORMAL), true));
    near(&track, bad, p, 1.);
    let good = bad + Duration::from_millis(8);
    assert!(frame(&mut track, QHD, good, p, Some(GRASS), true));
    near(&track, good, p, 1.);
    assert_eq!(track.position(good + Duration::from_millis(500)), None);
}

#[test]
fn a_real_relocation_is_confirmed_by_the_next_distinct_frame() {
    let t = Instant::now();
    let mut track = Track::default();
    let p = [975., 752.];
    assert!(frame(&mut track, QHD, t, p, Some(NORMAL), true));
    let next = t + Duration::from_millis(100);
    assert!(!frame(
        &mut track,
        QHD,
        next,
        [1725., 752.],
        Some(NORMAL),
        true
    ));
    near(&track, next, p, 1.);
    let at = next + Duration::from_millis(8);
    assert!(frame(
        &mut track,
        QHD,
        at,
        [1728., 752.],
        Some(NORMAL),
        true
    ));
    near(&track, at, [1728., 752.], 2.);
}

#[test]
fn new_cursor_and_player_produce_one_projection_even_at_the_old_origin() {
    let mut mapper = MultiMapper::default();
    let mut out = vec![];
    let layout = Layout::smart(Some(Reference {
        display: [2560, 1440],
        crop: FULL,
    }));
    mapper.install(&layout, &mut out);
    mapper.set_target(
        Some(Target {
            canvas: QHD,
            route: Route {
                session: 1,
                object: 1,
                task: 1,
                display: 1,
                incarnation: 1,
                geometry: 1,
                transport: 1,
            },
        }),
        &mut out,
    );
    let old = [975., 752.];
    let new = [882., 752.];
    mapper.sample(Some([1280., 410.]), Some(old), &mut out);
    mapper.button(Physical(273), Edge::Press, 0, false, false, &mut out);
    assert_eq!(mapper.contacts(), 1);
    out.clear();
    mapper.sample(Some(old), Some(new), &mut out);
    assert_eq!(out.len(), 1);
    let [x, y] = aim::displacement(QHD, new, old, 0.1, 1.).unwrap();
    assert!(matches!(out[0].contact,Contact::Move(_,p) if p==[2390.+x,1240.+y]));
    assert_eq!(mapper.contacts(), 1);
    // If both cues disappear before release, do not switch to the profile
    // origin for the final MOVE and UP.
    mapper.set_player(None, &mut out);
    assert_eq!(out.len(), 1);
    assert!(mapper.crossing_center(new));
    assert!(!mapper.crossing_center([1280., 752.]));
    mapper.button(Physical(273), Edge::Release, 1, false, false, &mut out);
    assert!(matches!(out.last().unwrap().contact,Contact::Up(_,p) if p==[2390.+x,1240.+y]));
    // A new press with no visual cue uses the saved origin again.
    out.clear();
    mapper.button(Physical(273), Edge::Press, 2, false, false, &mut out);
    assert!(matches!(out.last().unwrap().contact,Contact::Move(_,p) if p[0] < 2390.));
}

fn custom_frame(
    track: &mut Track,
    canvas: Canvas,
    at: Instant,
    center: Point,
    ring: Option<[u8; 4]>,
    marker: Option<(f64, f64)>,
    false_ring: Option<Point>,
) -> bool {
    let scale = canvas.short() / 1440.;
    track.observe(canvas, at, |row, left, out| {
        for (i, pixel) in out.iter_mut().enumerate() {
            let px = left as f64 + i as f64 + 0.5;
            let py = row as f64 + 0.5;
            let dx = (px - center[0]) / scale;
            let dy = (py - center[1]) / scale;
            let edge = (dx.hypot(dy * 1.24) - 81.).abs() < 4.5;
            let marker_hit = marker.is_some_and(|(from, to)| {
                let dx = (px - center[0]) / scale;
                dx >= from && dx <= to && (dy + 241.).abs() < 12.
            });
            let false_hit = false_ring.is_some_and(|other| {
                let x = (px - other[0]) / scale;
                let y = (py - other[1]) / scale;
                (x.hypot(y * 1.24) - 81.).abs() < 4.5
            });
            let p = if marker_hit {
                [0, 255, 51, 255]
            } else if dx.abs() < 72. && (dy + 187.).abs() < 9. {
                NORMAL
            } else if !(dx < 0. && dy.abs() < 22.) && edge {
                ring.unwrap_or_default()
            } else if false_hit {
                NORMAL
            } else {
                [0; 4]
            };
            *pixel = u32::from_le_bytes(p);
        }
    })
}

#[test]
fn deep_bush_ring_color_and_partly_hidden_name_keep_tracking() {
    let mut track = Track::default();
    let t = Instant::now();
    let p = [962., 752.];
    // Calibrate the marker offset and size while the ring and full name are visible.
    assert!(frame(&mut track, QHD, t, p, Some([38, 158, 44, 255]), true));
    near(&track, t, p, 2.);
    // Deeper grass darkens the translucent ring below the legacy range, and
    // the right side of the name is covered. Tracking must not fall back to
    // the layout origin or jump to another direction.
    let mut x = p[0];
    for i in 1..=12 {
        let at = t + Duration::from_millis(50 + i * 8);
        x += 2.;
        assert!(custom_frame(
            &mut track,
            QHD,
            at,
            [x, p[1]],
            None,
            Some((-45., 0.)),
            None
        ));
        near(&track, at, [x, p[1]], 3.);
    }
    // The darker bush ring itself is accepted when it becomes visible.
    assert!(custom_frame(
        &mut track,
        QHD,
        t + Duration::from_millis(220),
        [x, p[1]],
        Some([38, 158, 44, 255]),
        Some((-45., 0.)),
        None
    ));
    near(&track, t + Duration::from_millis(220), [x, p[1]], 2.);
}

#[test]
fn persistent_false_bush_circle_cannot_drag_aim_away_from_the_marker() {
    let mut track = Track::default();
    let t = Instant::now();
    let p = [975., 752.];
    assert!(frame(&mut track, QHD, t, p, Some(NORMAL), true));
    for i in 1..=8 {
        let at = t + Duration::from_millis(i * 16);
        assert!(custom_frame(
            &mut track,
            QHD,
            at,
            p,
            None,
            Some((-45., 45.)),
            Some([p[0] + 60., p[1]])
        ));
        near(&track, at, p, 2.);
    }
}
