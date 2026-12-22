pub mod aim;
pub mod apps;
pub mod control;
pub mod fps;
pub mod geometry;
pub mod i18n;
pub mod mapper;
pub mod msg;
pub mod multi;
pub mod placement;
pub mod profile;
pub mod profiles;
pub mod ring;
pub mod viewport;

pub const STARR_VERSION: &str = "0.5.5";
pub const GAME_PACKAGE: &str = "com.supercell.brawlstars";
pub const PROBE_PACKAGE: &str = "org.starrkeymapper.probe";

/// Each supported wire version has a separately built DroidLoom presenter.
pub const fn supports_input_abi(abi: u16) -> bool {
    matches!(abi, 9 | 10)
}
