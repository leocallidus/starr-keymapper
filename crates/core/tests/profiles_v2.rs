use starr_core::{
    geometry::{FULL, Reference},
    mapper::{Contact, Edge, Output, Role, Route, Target},
    multi::MultiMapper,
    profile::{Action, Binding, Kind, Physical, Profile},
    profiles::{self, Clipboard, Element, ElementKind, Layout, Shape, Store},
};
use std::collections::HashSet;

fn legacy() -> Profile {
    let mut profile = Profile::default();
    profile.geometry.reference = Some(Reference {
        display: [1920, 1080],
        crop: FULL,
    });
    profile
}

fn target(store: &Store, task: u64) -> Target {
    Target {
        canvas: store.active().canvas([1920, 1080]).unwrap(),
        route: Route {
            session: 1,
            object: task,
            task,
            display: 0,
            incarnation: 2,
            geometry: 3,
            transport: 4,
        },
    }
}

fn press(mapper: &mut MultiMapper, key: u16, time: u64, out: &mut Vec<Output>) {
    assert!(mapper.button(Physical(key), Edge::Press, time, false, false, out));
}

#[test]
fn creation_chooses_the_first_free_number_without_renaming_profiles() {
    let mut store = Store::from_legacy(&legacy()).unwrap();
    let base = "Новая раскладка";
    assert_eq!(store.available_name(base), base);
    assert_eq!(store.available_name("Smart"), "Smart 2");
    for existing in [base, "Новая раскладка 2", "Новая раскладка 4", base]
    {
        store.profiles.push(Layout::empty(existing, None));
    }
    let original = store.clone();
    let next = store.available_name(base);
    assert_eq!(next, "Новая раскладка 3");
    assert_eq!(store, original);
    store.profiles.push(Layout::empty(&next, None));
    assert_eq!(store.available_name(base), "Новая раскладка 5");
}

#[test]
fn migration_preserves_profile_and_failed_save_preserves_previous_revision() {
    let original = legacy();
    let directory = tempfile::tempdir().unwrap();
    let v1 = directory.path().join("profile.json");
    let v2 = directory.path().join("profiles-v2.json");
    starr_core::control::save_profile(&v1, &original).unwrap();
    let before = std::fs::read(&v1).unwrap();
    let mut store = Store::from_legacy(&original).unwrap();
    let layout = store.active();
    assert_eq!(layout.reference, original.geometry.reference);
    for (element, point) in layout.elements.iter().zip([
        original.geometry.movement_center,
        original.geometry.quick_attack,
        original.geometry.attack_center,
    ]) {
        assert_eq!(element.shape.point(), point);
        for slot in element.shape.slots() {
            assert_eq!(
                element.shape.binding(*slot),
                Some(original.bindings.get(*slot))
            );
        }
    }
    profiles::save(&v2, &store, None).unwrap();
    assert_eq!(profiles::load(&v2).unwrap(), Some(store.clone()));
    store.revision += 1;
    assert!(profiles::save(&v2, &store, None).is_err());
    assert_eq!(profiles::load(&v2).unwrap().unwrap().revision, 0);
    std::fs::write(&v2, b"{").unwrap();
    assert!(profiles::save(&v2, &store, Some(0)).is_err());
    assert_eq!(std::fs::read(v2).unwrap(), b"{");
    assert_eq!(std::fs::read(v1).unwrap(), before);
}

#[test]
fn paste_keeps_group_geometry_and_reassigns_only_on_confirmation() {
    let mut store = Store::from_legacy(&legacy()).unwrap();
    let layout = store.active_mut();
    let ids = layout.elements[1..]
        .iter()
        .map(|e| e.id.clone())
        .collect::<HashSet<_>>();
    let clipboard = Clipboard::copy(layout, &ids).unwrap();
    let paste = clipboard.paste(layout, Some([0.6, 0.6])).unwrap();
    assert_eq!(paste.missing.len(), 2);
    assert_eq!(layout.elements[3].shape.point(), [0.6, 0.6]);
    assert!(
        layout.elements[3..]
            .iter()
            .all(|e| !e.enabled && !ids.contains(&e.id))
    );
    assert_eq!(layout.elements[3].group_id, layout.elements[4].group_id);
    assert_ne!(layout.elements[3].group_id, layout.elements[1].group_id);
    let binding = layout.elements[1].shape.binding(Action::Quick).cloned();
    assert!(
        layout
            .assign(&paste.ids[0], Action::Quick, binding.clone(), false)
            .is_err()
    );
    assert!(layout.elements[1].enabled);
    layout
        .assign(&paste.ids[0], Action::Quick, binding, true)
        .unwrap();
    assert!(!layout.elements[1].enabled);
    assert!(layout.elements[3].shape.ready());
    store.validate().unwrap();
}

#[test]
fn collection_round_trips_1024_elements_and_enforces_budget() {
    let mut store = Store::from_legacy(&legacy()).unwrap();
    for _ in 3..1024 {
        store
            .active_mut()
            .elements
            .push(Element::template(ElementKind::Aim, [0.5, 0.5]));
    }
    let bytes = store.encoded().unwrap();
    assert_eq!(serde_json::from_slice::<Store>(&bytes).unwrap(), store);
    assert!(profiles::encoded(&store, 1024).is_err());
}

#[test]
fn two_independent_taps_keep_slots_and_a_third_gesture_never_replays() {
    let mut store = Store::from_legacy(&legacy()).unwrap();
    let layout = store.active_mut();
    for (code, point) in [(33, [0.4, 0.7]), (19, [0.6, 0.7])] {
        let mut tap = Element::new(
            "Касание",
            Shape::Tap {
                point,
                binding: Binding::from_physical(Kind::Key, Physical(code)),
            },
        );
        tap.enabled = true;
        layout.elements.push(tap);
    }
    let mut out = Vec::new();
    let mut mapper = MultiMapper::default();
    mapper.install(store.active(), &mut out);
    mapper.set_target(Some(target(&store, 1)), &mut out);
    press(&mut mapper, 57, 0, &mut out);
    press(&mut mapper, 33, 0, &mut out);
    press(&mut mapper, 19, 0, &mut out);
    assert_eq!(out.len(), 2);
    assert!(matches!(out[0].contact, Contact::Down(Role::Movement, _)));
    assert_eq!(out[1].contact, Contact::Down(Role::Attack, [768.0, 756.0]));
    assert_eq!(mapper.rejected(), 1);
    mapper.tick(35_000_000, &mut out);
    assert_eq!(mapper.deadline(), None);
    assert_eq!(out.len(), 2);
    assert!(mapper.button(
        Physical(33),
        Edge::Release,
        36_000_000,
        false,
        false,
        &mut out
    ));
    assert_eq!(out[2].contact, Contact::Up(Role::Attack, [768.0, 756.0]));
    assert!(mapper.has_contacts());
    assert!(mapper.button(
        Physical(57),
        Edge::Release,
        37_000_000,
        false,
        false,
        &mut out
    ));
    assert_eq!(out.len(), 4);
    assert!(!mapper.has_contacts());
    assert!(mapper.button(
        Physical(19),
        Edge::Repeat,
        40_000_000,
        false,
        false,
        &mut out
    ));
    assert!(mapper.button(
        Physical(19),
        Edge::Release,
        49_000_000,
        false,
        false,
        &mut out
    ));
    assert_eq!(out.len(), 4);
}

#[test]
fn normal_aim_cancel_restores_only_movement_and_route_change_retires_it() {
    let store = Store::from_legacy(&legacy()).unwrap();
    let mut mapper = MultiMapper::default();
    let mut out = Vec::new();
    mapper.install(store.active(), &mut out);
    let route = target(&store, 1);
    mapper.set_target(Some(route), &mut out);
    mapper.cursor(Some([1500.0, 540.0]), &mut out);
    press(&mut mapper, 273, 1, &mut out);
    press(&mut mapper, 17, 1, &mut out);
    assert_eq!(out.len(), 4);
    assert!(matches!(out[0].contact, Contact::Down(Role::Movement, _)));
    assert!(matches!(out[2].contact, Contact::Down(Role::Attack, _)));
    out.clear();
    press(&mut mapper, 15, 2, &mut out);
    assert_eq!(out[0].contact, Contact::Cancel);
    assert!(matches!(out[1].contact, Contact::Down(_, _)));
    assert!(matches!(out[2].contact, Contact::Move(_, _)));
    assert!(out.iter().all(|e| e.route == route.route));
    out.clear();
    mapper.set_target(Some(target(&store, 2)), &mut out);
    assert_eq!(
        out,
        vec![Output {
            contact: Contact::Cancel,
            route: route.route
        }]
    );
    out.clear();
    press(&mut mapper, 17, 50, &mut out);
    assert!(mapper.button(Physical(273), Edge::Release, 51, false, false, &mut out));
    assert!(out.is_empty());
}

#[test]
fn legacy_and_migrated_motion_take_the_same_path() {
    use starr_core::mapper::Mapper;
    let legacy = legacy();
    let store = Store::from_legacy(&legacy).unwrap();
    let target = target(&store, 1);
    let mut before = Mapper::default();
    let mut after = MultiMapper::default();
    let mut v1 = Vec::new();
    let mut v2 = Vec::new();
    after.install(store.active(), &mut v2);
    before.set_target(Some(target), &mut v1);
    after.set_target(Some(target), &mut v2);
    let start = Some([1600., 700.]);
    before.cursor(start, &legacy, &mut v1);
    after.cursor(start, &mut v2);
    for (time, key, edge) in [
        (1, 17, Edge::Press),
        (2, 32, Edge::Press),
        (3, 273, Edge::Press),
        (4, 273, Edge::Release),
        (5, 57, Edge::Press),
        (6, 32, Edge::Release),
        (7, 17, Edge::Release),
        (35_000_005, 57, Edge::Release),
    ] {
        assert_eq!(
            before.button(Physical(key), edge, time, false, false, &legacy, &mut v1),
            after.button(Physical(key), edge, time, false, false, &mut v2),
        );
    }
    assert_eq!(v1, v2);
}

#[test]
fn waits_for_a_fresh_aim_after_capacity_is_exhausted() {
    let mut store = Store::from_legacy(&legacy()).unwrap();
    let layout = store.active_mut();
    let ids = layout.add_smart().unwrap();
    let tap = layout.elements.iter_mut().find(|e| e.id == ids[3]).unwrap();
    tap.enabled = true;
    let aim = layout.elements.iter_mut().find(|e| e.id == ids[0]).unwrap();
    aim.enabled = true;
    let mut mapper = MultiMapper::default();
    let mut out = Vec::new();
    mapper.install(store.active(), &mut out);
    mapper.set_target(Some(target(&store, 1)), &mut out);
    mapper.cursor(Some([960.0, 564.0]), &mut out);
    press(&mut mapper, 18, 1, &mut out); // E waiting at neutral.
    press(&mut mapper, 17, 1, &mut out); // Movement and R use both slots.
    press(&mut mapper, 19, 1, &mut out);
    mapper.cursor(Some([1400.0, 780.0]), &mut out);
    assert_eq!(mapper.rejected(), 1);
    assert_eq!(out.len(), 3);
    assert!(mapper.button(
        Physical(19),
        Edge::Release,
        35_000_001,
        false,
        false,
        &mut out
    ));
    out.clear();
    mapper.cursor(Some([1300.0, 750.0]), &mut out);
    assert!(mapper.button(
        Physical(18),
        Edge::Release,
        35_000_002,
        false,
        false,
        &mut out
    ));
    assert!(out.is_empty());
    press(&mut mapper, 18, 35_000_003, &mut out);
    assert!(matches!(
        out.first().unwrap().contact,
        Contact::Down(Role::Attack, _)
    ));
}

#[test]
fn exported_profile_requires_version_and_import_allocates_its_own_ids() {
    let mut store = Store::from_legacy(&legacy()).unwrap();
    // A real fractional coordinate from a fullscreen drag.
    *store.active_mut().elements[0].shape.point_mut() = [0.19940470377604166, 0.7432684895833334];
    let original = store.active();
    let blob = profiles::export(original).unwrap();
    let imported = profiles::import(&blob).unwrap();
    assert_ne!(original.id, imported.id);
    assert_ne!(original.groups[0].id, imported.groups[0].id);
    assert_eq!(original.reference, imported.reference);
    for (old, new) in original.elements.iter().zip(&imported.elements) {
        assert_ne!(old.id, new.id);
        assert_eq!(old.shape, new.shape);
    }
    let mut invalid: serde_json::Value = serde_json::from_slice(&blob).unwrap();
    invalid["schema_version"] = 99.into();
    assert!(profiles::import(&serde_json::to_vec(&invalid).unwrap()).is_err());
    let bytes = vec![0x42; starr_core::control::TRANSFER_CHUNK];
    let encoded = starr_core::control::encode_chunk(&bytes);
    assert_eq!(
        starr_core::control::decode_chunk(&encoded, bytes.len()).unwrap(),
        bytes
    );
    assert!(starr_core::control::decode_chunk(&encoded, bytes.len() - 1).is_err());
}

#[test]
fn copies_keep_relative_positions_across_profiles_and_reserve_free_inputs() {
    let store = Store::from_legacy(&legacy()).unwrap();
    let source = store.active();
    let selected = source.elements.iter().map(|e| e.id.clone()).collect();
    let clipboard = Clipboard::copy(source, &selected).unwrap();
    let mut other = profiles::Layout::empty(
        "Другой профиль",
        Some(Reference {
            display: [1600, 900],
            crop: FULL,
        }),
    );
    let first = clipboard.paste(&mut other, Some([0.12, 0.80])).unwrap();
    assert!(first.missing.is_empty());
    assert!(other.elements.iter().all(|e| e.enabled));
    let after_first = other.clone();
    let second = clipboard.paste(&mut other, None).unwrap();
    assert_eq!(second.missing.len(), 6);
    assert_eq!(other.elements[..3], after_first.elements);
    assert!(second.ids.iter().all(|id| !first.ids.contains(id)));
    assert_eq!(other.groups.len(), 2);
    for committed in [0, 3] {
        let changes: Vec<_> = other.elements[committed..committed + 3]
            .iter()
            .zip(&source.elements)
            .map(|(paste, original)| {
                let [px, py] = paste.shape.point();
                let [x, y] = original.shape.point();
                [px - x, py - y]
            })
            .collect();
        assert!(
            changes
                .iter()
                .all(|d| d.iter().zip(changes[0]).all(|(a, b)| (a - b).abs() < 1e-10))
        );
    }
    other.validate().unwrap();
}

#[test]
fn waiting_aim_reserves_only_its_group() {
    let mut store = Store::from_legacy(&legacy()).unwrap();
    let ids = store.active_mut().add_smart().unwrap();
    for element in &mut store.active_mut().elements {
        if ids.contains(&element.id) {
            element.enabled = true;
        }
    }
    let mut mapper = MultiMapper::default();
    let mut out = Vec::new();
    mapper.install(store.active(), &mut out);
    mapper.set_target(Some(target(&store, 1)), &mut out);
    mapper.cursor(Some([960.0, 564.0]), &mut out);
    press(&mut mapper, 18, 1, &mut out); // E reserves the super group at neutral.
    press(&mut mapper, 16, 1, &mut out); // Q belongs to the same group.
    assert!(out.is_empty());
    press(&mut mapper, 57, 1, &mut out); // Space belongs to the primary group.
    assert_eq!(out.len(), 1);
    mapper.cursor(Some([1350.0, 650.0]), &mut out);
    assert_eq!(mapper.contacts(), 2);
    let send = |mapper: &mut MultiMapper, key, time, out: &mut Vec<Output>| {
        mapper.button(Physical(key), Edge::Release, time, false, false, out)
    };
    assert!(send(&mut mapper, 16, 2, &mut out));
    assert_eq!(mapper.contacts(), 2);
    assert!(send(&mut mapper, 18, 3, &mut out));
    assert_eq!(mapper.contacts(), 1);
    assert!(matches!(
        out[out.len() - 2].contact,
        Contact::Move(Role::Attack, _)
    ));
    assert!(matches!(
        out.last().unwrap().contact,
        Contact::Up(Role::Attack, _)
    ));
}

#[test]
fn mouse_tap_survives_repeat_and_cancels_on_route_loss() {
    let mut store = Store::from_legacy(&legacy()).unwrap();
    let mut tap = Element::new(
        "Mouse",
        Shape::Tap {
            point: [0.25, 0.5],
            binding: Binding::from_physical(Kind::Button, Physical(274)),
        },
    );
    tap.enabled = true;
    store.active_mut().elements.push(tap);
    let mut mapper = MultiMapper::default();
    let mut out = vec![];
    mapper.install(store.active(), &mut out);
    let first = target(&store, 1);
    mapper.set_target(Some(first), &mut out);
    press(&mut mapper, 274, 0, &mut out);
    press(&mut mapper, 274, 1, &mut out);
    assert!(mapper.button(
        Physical(274),
        Edge::Repeat,
        1_000_000_000,
        false,
        false,
        &mut out
    ));
    mapper.tick(5_000_000_000, &mut out);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].contact, Contact::Down(Role::Movement, [480., 540.]));
    mapper.set_target(None, &mut out);
    mapper.set_target(Some(target(&store, 2)), &mut out);
    assert!(mapper.button(
        Physical(274),
        Edge::Release,
        5_000_000_001,
        false,
        false,
        &mut out
    ));
    assert_eq!(out.len(), 2);
    assert_eq!(
        out[1],
        Output {
            contact: Contact::Cancel,
            route: first.route
        }
    );
    assert!(!mapper.has_contacts());
}

#[test]
fn fixed_taps_are_opt_in_and_expire_even_while_pressed() {
    let mut store = Store::smart();
    assert!(
        store
            .profiles
            .iter()
            .flat_map(|p| &p.elements)
            .all(|e| !e.single_tap)
    );
    assert!(
        !serde_json::to_string(&store)
            .unwrap()
            .contains("single_tap")
    );
    let tap = store
        .active_mut()
        .elements
        .iter_mut()
        .find(|e| {
            matches!(e.shape, Shape::Tap { .. })
                && e.shape.binding(Action::Quick).and_then(|b| b.physical()) == Some(Physical(57))
        })
        .unwrap();
    tap.single_tap = true;
    let store: Store = serde_json::from_slice(&serde_json::to_vec(&store).unwrap()).unwrap();
    let mut mapper = MultiMapper::default();
    let mut out = vec![];
    mapper.install(store.active(), &mut out);
    mapper.set_target(Some(target(&store, 1)), &mut out);
    press(&mut mapper, 57, 0, &mut out);
    assert_eq!(mapper.deadline(), Some(35_000_000));
    mapper.tick(35_000_000, &mut out);
    assert!(!mapper.has_contacts());
    assert!(mapper.button(
        Physical(57),
        Edge::Release,
        500_000_000,
        false,
        false,
        &mut out
    ));
    assert_eq!(out.len(), 2);
    assert!(matches!(out[1].contact, Contact::Up(..)));
}
