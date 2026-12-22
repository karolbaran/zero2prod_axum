pub mod control {
    mod configuration_provider;
    pub use configuration_provider::{get_dbconnection, get_settings};
}
pub mod entity {
    mod app_settings_entities;
    pub use app_settings_entities::Settings;
}
