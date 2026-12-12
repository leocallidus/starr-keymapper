use starr_core::{
    geometry::{Canvas, FULL, Point, Reference},
    profile::{Action, Binding, Kind, Physical, Profile},
    profiles::{Element, ElementKind, Layout, Shape, Store},
    viewport::Zoom,
};

const LOGICAL: [u32; 2] = [1280, 720];

#[test]
fn smart_uses_the_measured_hud_and_keeps_the_selected_bindings() {
    let store = Store::smart();
    store.validate().unwrap();
    let elements = &store.active().elements;
    assert_eq!(elements.len(), 7);
    let hud = store.active().design_canvas().unwrap();
    for ((kind, point, codes), element) in [
        (ElementKind::Move, [112., 969.], &[17, 30, 31, 32][..]),
        (ElementKind::Tap, [1797., 903.], &[57][..]),
        (ElementKind::Aim, [1797., 903.], &[273][..]),
        (ElementKind::Aim, [1664., 956.], &[18][..]),
        (ElementKind::Tap, [1664., 956.], &[16][..]),
        (ElementKind::TapAim, [1748., 1022.], &[33][..]),
        (ElementKind::Tap, [1597., 1025.], &[19][..]),
    ]
    .into_iter()
    .zip(elements)
    {
        assert!(element.enabled);
        assert_eq!(element.shape.kind(), kind);
        assert!(
            hud.position(element.shape.point())
                .into_iter()
                .zip(point)
                .all(|(actual, expected)| (actual - expected).abs() < 1.0)
        );
        let bindings: Vec<_> = element
            .shape
            .slots()
            .iter()
            .map(|&slot| element.shape.binding(slot).unwrap().physical().unwrap().0)
            .collect();
        assert_eq!(bindings, codes);
    }
    for i in [2, 3, 5] {
        assert_eq!(
            hud.position(elements[i].shape.aim_geometry().unwrap().0),
            [960., 564.]
        );
    }
    assert_eq!(elements[1].group_id, elements[2].group_id);
    assert_eq!(elements[3].group_id, elements[4].group_id);
    assert_ne!(elements[1].group_id, elements[3].group_id);
}

#[test]
fn smart_fits_a_checked_crop_and_keeps_legacy_positions_on_import() {
    let reference = Reference {
        display: [1594, 899],
        crop: Canvas {
            origin: [0.035, 0.20],
            size: [0.935, 0.66],
        },
    };
    let smart = Layout::smart(Some(reference));
    smart.validate().unwrap();
    assert_eq!(
        smart.canvas(reference.display),
        reference.canvas(reference.display)
    );
    let full = Layout::smart(Some(Reference {
        display: [1920, 1080],
        crop: FULL,
    }));
    assert!(full.canvas([1824, 1080]).is_some());

    let legacy = Profile::default();
    let store = Store::from_legacy(&legacy).unwrap();
    assert_eq!(
        store.active().elements[0].shape.point(),
        legacy.geometry.movement_center
    );
    assert_eq!(
        store.active().elements[1].shape.point(),
        legacy.geometry.quick_attack
    );
    assert_eq!(
        store.active().elements[2].shape.point(),
        legacy.geometry.attack_center
    );
}

#[test]
fn adding_smart_fills_empty_layout_and_does_not_duplicate_a_custom_movement() {
    let reference = Some(Reference {
        display: LOGICAL,
        crop: FULL,
    });
    let mut empty = Layout::empty("Игровая", reference);
    assert_eq!(empty.add_smart().unwrap().len(), 7);
    let initial = empty.clone();
    assert!(empty.add_smart().unwrap().is_empty());
    assert_eq!(empty, initial);

    let mut legacy = Profile::default();
    legacy.geometry.reference = reference;
    legacy
        .bindings
        .set(
            Action::Up,
            Binding::from_physical(Kind::Key, Physical(35)).unwrap(),
        )
        .unwrap();
    let mut store = Store::from_legacy(&legacy).unwrap();
    let custom_move = store.active().elements[0].clone();
    assert_eq!(store.active_mut().add_smart().unwrap().len(), 4);
    assert_eq!(store.active().elements[0], custom_move);
    assert_eq!(
        store
            .active()
            .elements
            .iter()
            .filter(|e| e.shape.kind() == ElementKind::Move)
            .count(),
        1
    );
}

#[test]
fn merging_smart_preserves_a_conflicting_button() {
    let mut layout = Layout::empty("Моя раскладка", None);
    let mut original = Element::new(
        "Своя кнопка",
        Shape::Tap {
            point: [0.5, 0.5],
            binding: Binding::from_physical(Kind::Key, Physical(17)),
        },
    );
    original.enabled = true;
    layout.elements.push(original.clone());
    assert_eq!(layout.add_smart().unwrap().len(), 7);
    assert_eq!(layout.elements[0], original);
    let movement = &layout.elements[1];
    assert_eq!(movement.shape.kind(), ElementKind::Move);
    assert!(!movement.enabled && movement.shape.binding(Action::Up).is_none());
    assert_eq!(
        movement.shape.binding(Action::Right).unwrap().physical(),
        Some(Physical(32))
    );
    assert!(layout.add_smart().unwrap().is_empty());
    layout.validate().unwrap();
}

fn near(a: Point, b: Point) -> bool {
    a.into_iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-8)
}

#[test]
fn zoom_anchors_the_pointer_and_round_trips_crop_and_layer_coordinates() {
    let anchor = [600.0, 385.0];
    let base = Zoom::default();
    let zoom = base.change(3, anchor, LOGICAL);
    assert_eq!(zoom.percent(), 200);
    assert!(near(zoom.task_point(anchor, LOGICAL), anchor));
    let game = Canvas {
        origin: [84.0, 38.0],
        size: [1100.0, 656.0],
    };
    let point = [0.405, 0.618];
    let projected = zoom.preview_canvas(game, LOGICAL);
    let preview = projected.position(point);
    assert!(near(
        game.normalize(zoom.task_point(preview, LOGICAL)).unwrap(),
        point
    ));
    assert!(near(
        zoom.preview_point(game.position(point), LOGICAL),
        preview
    ));

    let full = [0, 0, 1280, 720];
    let (screen, crop) = zoom.clip_layer(full, LOGICAL).unwrap();
    assert_eq!(screen, full);
    assert_eq!(crop, zoom.crop());
    let partial = [400, 200, 200, 140];
    let (screen, source) = zoom.clip_layer(partial, LOGICAL).unwrap();
    assert!(screen[0] >= 0 && screen[0] + screen[2] <= 1280);
    assert!(screen[1] >= 0 && screen[1] + screen[3] <= 720);
    assert!(near(
        zoom.preview_point(
            [
                400.0 + source.origin[0] * 200.0,
                200.0 + source.origin[1] * 140.0
            ],
            LOGICAL
        ),
        screen[..2]
            .try_into()
            .map(|p: [i32; 2]| p.map(f64::from))
            .unwrap()
    ));
    assert!(zoom.clip_layer([0, 0, 80, 80], LOGICAL).is_none());
}

#[test]
fn zoom_pan_is_bounded_and_reset_removes_the_preview_transform() {
    let zoom = Zoom::default().change(99, [640.0, 360.0], LOGICAL);
    assert_eq!(zoom.percent(), 400);
    let edge = zoom.pan([-5000.0, 5000.0], LOGICAL);
    assert_eq!(edge.crop().origin, [0.75, 0.0]);
    assert_eq!(edge.change(-99, [40.0, 50.0], LOGICAL), Zoom::default());
}
