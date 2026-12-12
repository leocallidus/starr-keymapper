use starr_core::{
    i18n::{
        Language::{English, Russian},
        Preference, detect,
    },
    msg,
    profiles::Store,
};

#[test]
fn system_language_respects_locale_priority_lists_and_region_tags() {
    let language = |pairs: &[(&str, &str)]| {
        detect(|key| {
            pairs
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.to_string())
        })
    };
    assert_eq!(language(&[("LANG", "ru_RU.UTF-8")]), Russian);
    assert_eq!(
        language(&[("LC_MESSAGES", "ru-KZ"), ("LANG", "en_US")]),
        Russian
    );
    assert_eq!(
        language(&[("LC_MESSAGES", "ru_RU"), ("LC_ALL", "en_GB")]),
        English
    );
    assert_eq!(
        language(&[("LANGUAGE", "de:RU:en"), ("LANG", "en")]),
        Russian
    );
    assert_eq!(language(&[("LANGUAGE", "en:ru"), ("LANG", "ru")]), English);
    assert_eq!(
        language(&[("LC_ALL", "C.UTF-8"), ("LANG", "ru_RU")]),
        Russian
    );
    assert_eq!(language(&[("LANG", "fr_FR")]), English);
    assert_eq!(language(&[]), English);
}

#[test]
fn switching_languages_never_rewrites_profile_data() {
    let mut store = Store::smart();
    store.active_mut().elements[0].name = "Custom Ёж".into();
    let before = store.encoded().unwrap();
    for (locale, title, action, group) in [
        (Preference::En, "Layouts", "Manual aim", "Main attack"),
        (
            Preference::Ru,
            "Раскладки",
            "Ручной прицел",
            "Основная атака",
        ),
    ] {
        locale.apply();
        assert_eq!(msg::PROFILES.get(), title);
        assert_eq!(store.active().elements[0].label(), "Custom Ёж");
        assert_eq!(store.active().elements[2].label(), action);
        assert_eq!(store.active().groups[0].label(), group);
        assert_eq!(store.encoded().unwrap(), before);
        assert_eq!(store.active().name, "Smart FullHD");
    }
    Preference::Auto.apply();
}
