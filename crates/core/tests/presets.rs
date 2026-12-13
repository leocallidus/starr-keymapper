use starr_core::{
    geometry::FULL,
    profile::Profile,
    profiles::{self, Layout, Preset, Shape, Store},
};

#[test]
fn factory_profiles_cover_both_displays_and_have_stable_ids() {
    let store = Store::smart();
    assert_eq!(store, Store::smart());
    store.validate().unwrap();
    assert_eq!(store.profiles.len(), 2);
    for (preset, name, size, centers, origin) in [
        (
            Preset::FullHd,
            "Smart FullHD",
            [1920, 1080],
            [
                [112., 969.],
                [1797., 903.],
                [1664., 956.],
                [1748., 1022.],
                [1597., 1025.],
            ],
            [960., 564.],
        ),
        (
            Preset::Qhd,
            "Smart 2K",
            [2560, 1440],
            [
                [116., 1326.],
                [2390., 1240.],
                [2296., 1290.],
                [2380., 1370.],
                [2224., 1380.],
            ],
            [1280., 752.],
        ),
    ] {
        let p = store.profiles.iter().find(|p| p.id == preset.id()).unwrap();
        assert_eq!(p.name, name);
        assert_eq!(p.reference.unwrap().crop, FULL);
        assert_eq!(p.reference.unwrap().display, size);
        assert_eq!(Preset::for_display(size), Some(preset));
        let canvas = p.canvas(size).unwrap();
        assert_eq!(p.elements.len(), 7);
        for (element, i) in p.elements.iter().zip([0, 1, 1, 2, 2, 3, 4]) {
            assert!(element.enabled && element.shape.ready());
            assert_eq!(
                canvas.position(element.shape.point()).map(f64::round),
                centers[i]
            );
            if let Some((point, radius, sensitivity)) = element.shape.aim_geometry() {
                assert_eq!(canvas.position(point), origin);
                assert_eq!(sensitivity, 1.);
                assert_eq!(radius, 0.1);
            }
        }
    }
}

#[test]
fn adding_presets_to_a_v2_store_is_idempotent_and_preserves_existing_layouts() {
    let mut store = Store::from_legacy(&Profile::default()).unwrap();
    store.profiles.truncate(1);
    let mut qhd = Preset::Qhd.layout();
    qhd.reidentify();
    qhd.id = Preset::Qhd.id().to_owned();
    store.active_profile.clone_from(&qhd.id);
    store.profiles.push(qhd);
    let original = store.clone();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profiles-v2.json");
    std::fs::write(&path, original.encoded().unwrap()).unwrap();
    let mut loaded = profiles::load(&path).unwrap().unwrap();
    assert_eq!(loaded.profiles[..2], original.profiles);
    assert_eq!(loaded.active(), original.active());
    assert_eq!(loaded.profiles.len(), 3);
    assert_eq!(std::fs::read(&path).unwrap(), original.encoded().unwrap());
    loaded.revision += 1;
    profiles::save(&path, &loaded, Some(0)).unwrap();
    assert_eq!(profiles::load(&path).unwrap().unwrap(), loaded);
}

#[test]
fn editing_a_preset_saves_a_personal_copy_and_keeps_the_original() {
    let mut store = Store::smart();
    let before = store.active().clone();
    let Shape::AimStick { sensitivity, .. } = &mut store.active_mut().elements[2].shape else {
        panic!()
    };
    *sensitivity = 1.75;
    let changed = store.active().elements.clone();
    store.ensure_presets();
    assert_ne!(store.active().id, before.id);
    assert_eq!(store.active().name, "Smart FullHD 2");
    assert_eq!(store.active().elements, changed);
    assert!(store.profiles.contains(&before));
    store.ensure_presets();
    assert_eq!(store.profiles.len(), 3);
    store.validate().unwrap();
    let id = store.active_profile.clone();
    store.profiles.push(Layout::empty("Smart 2K", None));
    store.ensure_presets();
    assert_eq!(store.profiles.len(), 4);
    assert_eq!(store.active_profile, id);
}

#[test]
fn old_smart_gadget_radius_upgrades_without_duplicating_or_rewriting_custom_layouts() {
    let mut store = Store::smart();
    let mut custom = store.active().clone();
    custom.reidentify();
    custom.name = "My controls".into();
    store.active_profile.clone_from(&custom.id);
    store.profiles.push(custom);
    for layout in &mut store.profiles {
        for element in &mut layout.elements {
            if let Shape::TapAim { radius, .. } = &mut element.shape {
                *radius = 0.045;
            }
        }
    }
    let original = store.active().clone();
    store.ensure_presets();
    store.ensure_presets();
    assert_eq!(store.profiles.len(), 3);
    assert_eq!(store.active(), &original);
    assert_eq!(&store.profiles[..2], Store::smart().profiles.as_slice());
    store.validate().unwrap();
}
