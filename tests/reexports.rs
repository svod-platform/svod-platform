//! Compile-time checks for module availability and shared kernel type identity.

#[cfg(feature = "kernel")]
#[allow(dead_code)] // A kernel-only build has no static plugin types to test.
fn assert_static_plugin<P: svod::kernel::plugin::Plugin>() {}

#[test]
#[cfg(feature = "kernel")]
fn kernel_and_tracing_are_usable() {
    let _registry = svod::kernel::platform::Platform::new();
    let _context = svod::tracing::TraceContext::start(None);
}

#[test]
#[cfg(feature = "tracing")]
fn tracing_is_usable() {
    let _context = svod::tracing::TraceContext::start(None);
}

#[test]
#[cfg(feature = "host")]
fn host_reexports_a_builder() {
    let _builder = svod::host::build_app;
}

#[test]
#[cfg(feature = "kernel")]
fn plugin_types_share_the_kernel_contract() {
    // When enabled, each original type must implement the very same Plugin
    // trait reexported by the facade. A duplicated/incompatible kernel source
    // would fail these checks at compile time.
    #[cfg(feature = "audit")]
    assert_static_plugin::<svod::plugins::audit::AuditPlugin>();
    #[cfg(feature = "auth")]
    {
        assert_static_plugin::<svod::plugins::auth::AuthPlugin>();
        assert_static_plugin::<svod::plugins::auth::PasswordPlugin>();
        assert_static_plugin::<svod::plugins::auth::OidcPlugin>();
        assert_static_plugin::<svod::plugins::auth::TotpPlugin>();
        assert_static_plugin::<svod::plugins::auth::GeoIpPlugin>();
        assert_static_plugin::<svod::plugins::auth::ApiTokenPlugin>();
        assert_static_plugin::<svod::plugins::auth::OAuthPlugin>();
    }
    #[cfg(feature = "rbac")]
    assert_static_plugin::<svod::plugins::rbac::RbacPlugin>();
    #[cfg(feature = "cache-redis")]
    assert_static_plugin::<svod::plugins::cache_redis::CacheRedisPlugin>();
    #[cfg(feature = "catalog")]
    assert_static_plugin::<svod::plugins::catalog::CatalogPlugin>();
    #[cfg(feature = "event-notifications")]
    assert_static_plugin::<svod::plugins::event_notifications::EventNotifications>();
    #[cfg(feature = "eventbus")]
    assert_static_plugin::<svod::plugins::eventbus::EventBusPlugin>();
    #[cfg(feature = "files-s3")]
    assert_static_plugin::<svod::plugins::files_s3::FilesS3Plugin>();
    #[cfg(feature = "graphql")]
    assert_static_plugin::<svod::plugins::graphql::GraphqlPlugin>();
    #[cfg(feature = "history")]
    assert_static_plugin::<svod::plugins::history::HistoryPlugin>();
    #[cfg(feature = "plugin-host")]
    assert_static_plugin::<svod::plugins::host::PluginHost>();
    #[cfg(feature = "plugin-host-ui")]
    assert_static_plugin::<svod::plugins::host_ui::PluginHostUi>();
    #[cfg(feature = "i18n")]
    assert_static_plugin::<svod::plugins::i18n::I18nPlugin>();
    #[cfg(feature = "jobs-pg")]
    assert_static_plugin::<svod::plugins::jobs_pg::JobsPgPlugin>();
    #[cfg(feature = "notifications")]
    {
        assert_static_plugin::<svod::plugins::notifications::NotificationsPlugin>();
        assert_static_plugin::<svod::plugins::notifications::EmailNotificationsPlugin>();
    }
    #[cfg(feature = "notifications-static-channels")]
    {
        assert_static_plugin::<svod::plugins::notifications::WebPushNotificationsPlugin>();
        assert_static_plugin::<svod::plugins::notifications::TelegramNotificationsPlugin>();
    }
    #[cfg(feature = "observability")]
    assert_static_plugin::<svod::plugins::observability::ObservabilityPlugin>();
    #[cfg(feature = "platform-api")]
    assert_static_plugin::<svod::plugins::platform_api::PlatformApiPlugin>();
    #[cfg(feature = "scheduler")]
    assert_static_plugin::<svod::plugins::scheduler::JobSchedulerPlugin>();
    #[cfg(feature = "settings")]
    {
        assert_static_plugin::<svod::plugins::settings::SettingsPlugin>();
        assert_static_plugin::<svod::plugins::settings::SettingsEnvPlugin>();
        assert_static_plugin::<svod::plugins::settings::SettingsAdminPlugin>();
    }
    #[cfg(feature = "sse")]
    assert_static_plugin::<svod::plugins::sse::SsePlugin>();
}

#[test]
#[cfg(feature = "protocol")]
fn protocol_is_exported() {
    let _: svod::protocol::v3::Delivery = svod_plugin_protocol::v3::Delivery::default();
}

#[test]
#[cfg(feature = "sdk")]
fn sdk_is_exported() {
    let _helper = svod::sdk::rate_limited;
}

#[test]
#[cfg(feature = "sdk-codegen")]
fn codegen_is_exported() {
    let _marker = svod::sdk_codegen::Bool::<true>;
}

#[test]
#[cfg(feature = "plugin-host-providers")]
fn host_providers_are_exported() {
    let _provider_factory = svod::plugins::host::providers::plugins;
}

#[test]
#[cfg(feature = "sdk-codegen")]
fn codegen_import_alias_is_usable() {
    use svod::sdk_codegen as svod_plugin_sdk_codegen;
    use svod_plugin_sdk_codegen as runtime;
    let _marker = runtime::Bool::<true>;
}
