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
