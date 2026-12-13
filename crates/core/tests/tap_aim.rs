use starr_core::{
    geometry::{FULL, Reference},
    mapper::{Contact, Edge, Output, Role, Route, Target},
    multi::MultiMapper,
    profile::{Action, Binding, Kind, Physical, Profile},
    profiles::{DEFAULT_HOLD_MS, Element, ElementKind, Store},
};

const HOLD: u64 = DEFAULT_HOLD_MS as u64 * 1_000_000;
const TAP: u64 = 35_000_000;
const GADGET: Physical = Physical(33);

fn mapper() -> (MultiMapper, Target) {
    let mut profile = Profile::default();
    profile.geometry.reference = Some(Reference {
        display: [1280, 720],
        crop: FULL,
    });
    let mut store = Store::from_legacy(&profile).unwrap();
    let layout = store.active_mut();
    let gadget = Element::template(ElementKind::TapAim, [0.8, 0.8]);
    let id = gadget.id.clone();
    layout.elements.push(gadget);
    layout
        .assign(
            &id,
            Action::Aim,
            Binding::from_physical(Kind::Key, GADGET),
            false,
        )
        .unwrap();
    layout.elements.last_mut().unwrap().enabled = true;
    let layout =
        starr_core::profiles::import(&starr_core::profiles::export(layout).unwrap()).unwrap();
    let target = Target {
        canvas: layout.canvas([1280, 720]).unwrap(),
        route: Route {
            session: 1,
            object: 1,
            task: 1,
            display: 0,
            incarnation: 2,
            geometry: 3,
            transport: 4,
        },
    };
    let mut mapper = MultiMapper::default();
    mapper.install(&layout, &mut Vec::new());
    (mapper, target)
}

fn edge(
    mapper: &mut MultiMapper,
    key: Physical,
    edge: Edge,
    time: u64,
    out: &mut Vec<Output>,
) -> bool {
    mapper.button(key, edge, time, false, false, out)
}

#[test]
fn short_press_taps_at_center_once_even_when_cursor_is_far_from_neutral() {
    let (mut mapper, target) = mapper();
    let mut out = Vec::new();
    mapper.set_target(Some(target), &mut out);
    mapper.cursor(Some([1000.0, 620.0]), &mut out);
    assert!(edge(&mut mapper, GADGET, Edge::Press, 0, &mut out));
    assert!(edge(&mut mapper, GADGET, Edge::Repeat, 1, &mut out));
    mapper.tick(HOLD - 2, &mut out);
    assert!(out.is_empty());
    assert!(edge(&mut mapper, GADGET, Edge::Release, HOLD - 1, &mut out));
    assert_eq!(out.len(), 1);
    let point = [1024.0, 576.0];
    assert_eq!(out[0].contact, Contact::Down(Role::Movement, point));
    assert!(edge(&mut mapper, GADGET, Edge::Press, HOLD, &mut out));
    assert!(edge(&mut mapper, GADGET, Edge::Release, HOLD + 1, &mut out));
    mapper.tick(HOLD - 1 + TAP, &mut out);
    assert_eq!(out.len(), 3);
    assert_eq!(out[1].contact, Contact::Up(Role::Movement, point));
    assert_eq!(out[2].contact, Contact::Down(Role::Movement, point));
    mapper.tick(HOLD + 1 + TAP, &mut out);
    assert_eq!(out[3].contact, Contact::Up(Role::Movement, point));
}

#[test]
fn holding_aims_and_releasing_sends_latest_position() {
    let (mut mapper, target) = mapper();
    let mut out = Vec::new();
    mapper.set_target(Some(target), &mut out);
    mapper.cursor(Some([640.0, 376.0]), &mut out);
    assert!(edge(&mut mapper, GADGET, Edge::Press, 0, &mut out));
    mapper.tick(HOLD, &mut out);
    assert!(out.is_empty());
    mapper.cursor(Some([930.0, 400.0]), &mut out);
    assert!(matches!(
        out.first().unwrap().contact,
        Contact::Down(Role::Movement, [1024.0, 576.0])
    ));
    mapper.cursor(Some([710.0, 600.0]), &mut out);
    let latest = out.last().unwrap().contact;
    assert!(edge(&mut mapper, GADGET, Edge::Release, HOLD + 1, &mut out));
    assert_eq!(out[out.len() - 2].contact, latest);
    let Contact::Move(role, end) = latest else {
        unreachable!()
    };
    assert_eq!(out.last().unwrap().contact, Contact::Up(role, end));
    assert!(mapper.deadline().is_none());
}

#[test]
fn long_neutral_tab_and_route_loss_do_not_emit_a_tap() {
    let (mut mapper, target) = mapper();
    let mut out = Vec::new();
    mapper.set_target(Some(target), &mut out);
    mapper.cursor(Some([640.0, 376.0]), &mut out);
    assert!(edge(&mut mapper, GADGET, Edge::Press, 0, &mut out));
    assert!(edge(&mut mapper, GADGET, Edge::Release, HOLD, &mut out));
    assert!(out.is_empty());
    assert!(edge(&mut mapper, GADGET, Edge::Press, HOLD + 1, &mut out));
    assert!(edge(
        &mut mapper,
        Physical(15),
        Edge::Press,
        HOLD + 2,
        &mut out
    ));
    assert!(edge(&mut mapper, GADGET, Edge::Release, HOLD + 3, &mut out));
    assert!(edge(&mut mapper, GADGET, Edge::Press, HOLD + 4, &mut out));
    mapper.set_target(None, &mut out);
    assert!(edge(&mut mapper, GADGET, Edge::Release, HOLD + 5, &mut out));
    assert!(out.is_empty());
}

#[test]
fn native_mouse_and_mapped_controls_can_be_held_in_either_order() {
    for mouse_first in [true, false] {
        let (mut mapper, target) = mapper();
        let mut out = Vec::new();
        mapper.set_target(Some(target), &mut out);
        mapper.cursor(Some([920.0, 330.0]), &mut out);
        if mouse_first {
            assert!(mapper.begin_mouse());
        }
        for key in [Physical(31), Physical(32), Physical(57), GADGET] {
            assert!(edge(&mut mapper, key, Edge::Press, 0, &mut out));
        }
        mapper.tick(HOLD, &mut out);
        if !mouse_first {
            assert!(mapper.begin_mouse());
        }
        assert_eq!(mapper.contacts(), 3);
        assert!(mapper.mouse_active());
        assert_eq!(mapper.rejected(), 0);
        assert!(!out.iter().any(|e| e.contact == Contact::Cancel));
        mapper.end_mouse();
        for key in [GADGET, Physical(32), Physical(57), Physical(31)] {
            assert!(edge(&mut mapper, key, Edge::Release, HOLD + 1, &mut out));
        }
        assert!(!mapper.has_contacts());
    }
}

#[test]
fn a_movement_can_start_with_the_mouse_already_down() {
    let (mut mapper, target) = mapper();
    let mut out = Vec::new();
    mapper.set_target(Some(target), &mut out);
    assert!(mapper.begin_mouse());
    assert!(edge(&mut mapper, Physical(17), Edge::Press, 0, &mut out));
    assert_eq!(mapper.contacts(), 1);
    assert!(matches!(out[0].contact, Contact::Down(..)));
    mapper.end_mouse();
    assert!(edge(&mut mapper, Physical(17), Edge::Release, 1, &mut out));
    assert!(matches!(out.last().unwrap().contact, Contact::Up(..)));
}

#[test]
fn edge_gadget_gets_full_travel_without_bending_the_drag_or_leaving_the_canvas() {
    use starr_core::profiles::Shape;
    let mut store = Store::smart();
    let layout = store.active_mut();
    let gadget = layout
        .elements
        .iter_mut()
        .find(|e| e.shape.kind() == ElementKind::TapAim)
        .unwrap();
    let Shape::TapAim {
        radius,
        sensitivity,
        ..
    } = &mut gadget.shape
    else {
        unreachable!()
    };
    *radius = 0.18;
    *sensitivity = 4.;
    let center = gadget.shape.point();
    let (_, mut target) = mapper();
    target.canvas = layout.canvas([1920, 1080]).unwrap();
    target.canvas.origin = [41., 87.];
    let button = target.canvas.position(center);
    let mut mapper = MultiMapper::default();
    let mut out = vec![];
    mapper.install(layout, &mut out);
    mapper.set_target(Some(target), &mut out);
    for (delta, full) in [
        ([-700., 0.], true),
        ([0., -470.], true),
        ([440., 440.], false),
        ([0., 440.], false),
    ] {
        let origin = target.canvas.position(starr_core::aim::DEFAULT_ORIGIN);
        let cursor = [origin[0] + delta[0], origin[1] + delta[1]];
        mapper.cursor(Some(cursor), &mut out);
        edge(&mut mapper, GADGET, Edge::Press, 0, &mut out);
        mapper.tick(HOLD, &mut out);
        edge(&mut mapper, GADGET, Edge::Release, HOLD + 1, &mut out);
        let Contact::Up(_, p) = out.last().unwrap().contact else {
            panic!()
        };
        assert!(target.canvas.normalize(p).is_some());
        let [dx, dy] =
            starr_core::aim::displacement(target.canvas, origin, cursor, 0.18, 4.).unwrap();
        let x = p[0] - button[0];
        let y = p[1] - button[1];
        assert!((x * dy - y * dx).abs() < 1e-6);
        if full {
            assert_eq!(x.hypot(y), 194.);
        } else {
            assert_eq!(p[1], 1166.);
        }
        assert_eq!(mapper.contacts(), 0);
    }
}

#[test]
fn tab_recenters_only_a_live_gadget_then_allows_a_fresh_hold() {
    let (mut mapper, target) = mapper();
    let mut out = vec![];
    mapper.set_target(Some(target), &mut out);
    mapper.cursor(Some([980., 200.]), &mut out);
    let tab = Physical(15);
    let movement = Physical(31);
    edge(&mut mapper, movement, Edge::Press, 0, &mut out);
    for n in 0..3 {
        let start = 2 * HOLD * n;
        out.clear();
        edge(&mut mapper, GADGET, Edge::Press, start, &mut out);
        mapper.tick(start + HOLD, &mut out);
        let Contact::Down(slot, button) = out[0].contact else {
            panic!()
        };
        assert_eq!(mapper.contacts(), 2);
        out.clear();
        edge(&mut mapper, tab, Edge::Press, start + HOLD + 1, &mut out);
        assert!(matches!(out.as_slice(), [
            Output {contact: Contact::Recenter(id, p), ..},
            Output {contact: Contact::Cancel, ..},
            Output {contact: Contact::Down(Role::Movement, _), ..},
            Output {contact: Contact::Move(Role::Movement, _), ..},
        ] if *id == slot && *p == button));
        out.clear();
        edge(&mut mapper, tab, Edge::Release, start + HOLD + 2, &mut out);
        edge(
            &mut mapper,
            GADGET,
            Edge::Release,
            start + HOLD + 3,
            &mut out,
        );
        assert!(out.is_empty());
        assert_eq!(mapper.contacts(), 1);
    }
    edge(&mut mapper, movement, Edge::Release, 6 * HOLD, &mut out);
    assert_eq!(mapper.contacts(), 0);
    assert_eq!(mapper.deadline(), None);
}

#[test]
fn route_loss_cancels_the_old_gadget_without_recentring_or_releasing_on_a_new_task() {
    let (mut mapper, target) = mapper();
    let mut out = vec![];
    mapper.set_target(Some(target), &mut out);
    mapper.cursor(Some([980., 200.]), &mut out);
    edge(&mut mapper, GADGET, Edge::Press, 0, &mut out);
    mapper.tick(HOLD, &mut out);
    assert_eq!(mapper.contacts(), 1);
    out.clear();
    let mut other = target;
    other.route.task += 1;
    mapper.set_target(Some(other), &mut out);
    edge(&mut mapper, GADGET, Edge::Release, HOLD + 1, &mut out);
    assert_eq!(
        out,
        vec![Output {
            route: target.route,
            contact: Contact::Cancel
        }]
    );
}
