use starr_core::{
    GAME_PACKAGE,
    apps::{Action, Applications, layout_path, valid_package},
    profiles::{self, Store},
};

const APP: &str = "org.example.App_2";

#[test]
fn membership_is_durable_and_brawl_stars_is_always_pinned() {
    let dir = tempfile::tempdir().unwrap();
    let game = dir.path().join("profiles-v2.json");
    let mut apps = Applications::load(&game).unwrap();
    assert_eq!(apps.list(), [GAME_PACKAGE]);
    assert!(apps.change(&game, GAME_PACKAGE, Action::Remove).is_err());
    assert!(apps.change(&game, APP, Action::Select).is_err());
    apps.change(&game, APP, Action::Add).unwrap();
    assert!(apps.change(&game, APP, Action::Add).is_err());
    let mut restored = Applications::load(&game).unwrap();
    assert_eq!(restored.list(), [GAME_PACKAGE, APP]);
    restored.change(&game, APP, Action::Select).unwrap();
    assert!(
        restored
            .change(&game, GAME_PACKAGE, Action::Remove)
            .is_err()
    );
    restored.change(&game, APP, Action::Remove).unwrap();
    assert_eq!(Applications::load(&game).unwrap().list(), [GAME_PACKAGE]);
    assert!(!game.exists());
}

#[test]
fn invalid_package_cannot_choose_a_storage_path() {
    let game = std::path::Path::new("/test/profiles-v2.json");
    for id in [
        "",
        ".",
        "..",
        "a..b",
        "foo.",
        ".foo",
        "a/b",
        "/absolute",
        "foo.\0",
        "../escape",
        "-flag",
        "a.3",
        "a b",
        &"x".repeat(256),
    ] {
        assert!(!valid_package(id), "{id:?}");
        assert!(layout_path(game, id).is_err());
    }
    assert_eq!(layout_path(game, GAME_PACKAGE).unwrap(), game);
    assert_ne!(
        layout_path(game, APP).unwrap(),
        layout_path(game, "app.two").unwrap()
    );
}

#[test]
fn isolated_layout_survives_removal_and_handles_portrait() {
    let dir = tempfile::tempdir().unwrap();
    let game = dir.path().join("profiles-v2.json");
    let mut apps = Applications::default();
    apps.change(&game, APP, Action::Add).unwrap();
    let path = layout_path(&game, APP).unwrap();
    let mut store = Store::application(APP);
    store.ensure_presets();
    assert_eq!(store.profiles.len(), 1);
    store.validate().unwrap();
    for size in [[540, 960], [1280, 720], [900, 900]] {
        assert_eq!(
            store.active().canvas(size).unwrap().size,
            size.map(f64::from)
        );
    }
    store.profiles[0].name = "My layout".into();
    profiles::save(&path, &store, None).unwrap();
    assert!(profiles::load_for(&path, GAME_PACKAGE).is_err());
    apps.change(&game, APP, Action::Remove).unwrap();
    apps.change(&game, APP, Action::Add).unwrap();
    let restored = profiles::load_for(&path, APP).unwrap().unwrap();
    assert_eq!(restored.active().name, "My layout");
    assert_eq!(restored.profiles.len(), 1);
    assert!(!game.exists());
    store.profiles.push(Store::smart().active().clone());
    assert!(store.validate().is_err());
}
