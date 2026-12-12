use starr_core::{
    geometry::FULL,
    placement::{Handle, Placement},
    profile::Profile,
};

#[test]
fn centers_are_dragged_in_canvas_space_and_stick_stays_inside() {
    let mut placement = Placement::new(Profile::default().geometry, [1920, 1080], true).unwrap();
    assert!(placement.move_handle(Handle::Movement, [0.20, 0.76]));
    assert_eq!(placement.geometry.movement_center, [0.20, 0.76]);
    assert!(placement.move_handle(Handle::Attack, [1.01, -0.02]));
    let canvas = placement.reference.canvas([1920, 1080]).unwrap();
    assert!(placement.geometry.validate_canvas(canvas));
    assert!(placement.geometry.attack_center[0] < 1.0);
    assert!(!placement.move_handle(Handle::TopLeft, [0.10, 0.08]));
    assert_eq!(placement.reference.crop, FULL);
}

#[test]
fn manual_crop_updates_markers_and_rejects_an_invalid_rectangle() {
    let mut placement = Placement::new(Profile::default().geometry, [1920, 1080], false).unwrap();
    assert!(placement.move_handle(Handle::TopLeft, [0.10, 0.05]));
    assert!(placement.move_handle(Handle::BottomRight, [0.92, 0.95]));
    let [x, y] = placement.position(Handle::Origin);
    assert!((x - 0.51).abs() < 1e-10);
    assert!((y - 0.50).abs() < 1e-10);
    for (handle, point) in [
        (Handle::TopLeft, [0.84, 0.64]),
        (Handle::BottomRight, [0.41, 0.96]),
        (Handle::Origin, [f64::NAN, 1.0]),
    ] {
        let before = placement.clone();
        assert!(!placement.move_handle(handle, point));
        assert_eq!(placement, before);
    }
    assert!(placement.move_handle(Handle::Quick, [0.70, 0.60]));
    let [x, y] = placement.position(Handle::Quick);
    assert!((x - 0.70).abs() < 1e-10);
    assert!((y - 0.60).abs() < 1e-10);
}

#[test]
fn invalid_radius_preview_keeps_the_previous_geometry() {
    let mut placement = Placement::new(Profile::default().geometry, [1920, 1080], true).unwrap();
    let before = placement.clone();
    assert!(placement.set_parameters(0.5, 0.4, 1.0).is_err());
    assert_eq!(placement, before);
    placement.set_parameters(0.11, 0.05, 2.0).unwrap();
    assert_eq!(placement.geometry.movement_radius, 0.11);
}
