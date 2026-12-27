//! Feature-selectable SVOD facade.
//!
//! The package is named `svod-platform`; the library is named `svod`.
//! The default features expose the kernel and tracing crates. Add `host`, the
//! static plugin features, or development-tool features to select additional APIs.
//! Every exposed module re-exports its original crate rather than wrapping or
//! duplicating its types.
//!
//! A feature makes the associated Rust API available. It does not initialize a
//! database, register a plugin, start a process, grant permission, or configure a
//! service. The application's `Product` remains the runtime composition root.

#![forbid(unsafe_code)]

#[cfg(feature = "host")]
pub use svod_host as host;
#[cfg(feature = "kernel")]
pub use svod_kernel as kernel;
#[cfg(feature = "tracing")]
pub use svod_tracing as tracing;

/// Static platform plugins. Select the corresponding Cargo features and
/// explicitly register the desired plugin instances in the product.
pub mod plugins {
    #[cfg(feature = "audit")]
    pub use svod_plugin_audit as audit;
    #[cfg(feature = "auth")]
    pub use svod_plugin_auth as auth;
    #[cfg(feature = "cache-redis")]
    pub use svod_plugin_cache_redis as cache_redis;
    #[cfg(feature = "catalog")]
    pub use svod_plugin_catalog as catalog;
    #[cfg(feature = "event-notifications")]
    pub use svod_plugin_event_notifications as event_notifications;
    #[cfg(feature = "eventbus")]
    pub use svod_plugin_eventbus as eventbus;
    #[cfg(feature = "files-s3")]
    pub use svod_plugin_files_s3 as files_s3;
    #[cfg(feature = "graphql")]
    pub use svod_plugin_graphql as graphql;
    #[cfg(feature = "history")]
    pub use svod_plugin_history as history;
    #[cfg(feature = "plugin-host")]
    pub use svod_plugin_host as host;
    #[cfg(feature = "plugin-host-ui")]
    pub use svod_plugin_host_ui as host_ui;
    #[cfg(feature = "i18n")]
    pub use svod_plugin_i18n as i18n;
    #[cfg(feature = "jobs-pg")]
    pub use svod_plugin_jobs_pg as jobs_pg;
    #[cfg(feature = "notifications")]
    pub use svod_plugin_notifications as notifications;
    #[cfg(feature = "observability")]
    pub use svod_plugin_observability as observability;
    #[cfg(feature = "platform-api")]
    pub use svod_plugin_platform_api as platform_api;
    #[cfg(feature = "rbac")]
    pub use svod_plugin_rbac as rbac;
    #[cfg(feature = "scheduler")]
    pub use svod_plugin_scheduler as scheduler;
    #[cfg(feature = "settings")]
    pub use svod_plugin_settings as settings;
    #[cfg(feature = "sse")]
    pub use svod_plugin_sse as sse;
}

/// Versioned dynamic-plugin RPC protocol.
#[cfg(feature = "protocol")]
pub use svod_plugin_protocol as protocol;
/// SDK for process-based dynamic plugins.
#[cfg(feature = "sdk")]
pub use svod_plugin_sdk as sdk;
/// Transport types used by generated OpenAPI clients.
#[cfg(feature = "sdk-codegen")]
pub use svod_plugin_sdk_codegen as sdk_codegen;
