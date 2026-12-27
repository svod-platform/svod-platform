//! Demonstrates explicit static plugin selection through the facade.
//!
//! Intended only for a local development shell without DATABASE_URL or PROD_MODE.
//! The example exposes an intentionally public greeting and platform metadata.

use axum::{Router, routing::get};
use svod::kernel::{
    AppState,
    authz::RoleModel,
    config::Config,
    domain::schema::ObjectSchema,
    plugin::{Plugin, PluginManifest},
    product::Product,
    runtime,
    storage::StorageMode,
};
use svod::plugins::platform_api::PlatformApiPlugin;

struct GreetingPlugin;

#[async_trait::async_trait]
impl Plugin for GreetingPlugin {
    fn manifest(&self) -> PluginManifest {
        PluginManifest {
            id: "greeting",
            name: "Greeting",
            version: env!("CARGO_PKG_VERSION"),
            kernel: "0.4",
            deps: &[],
            default_enabled: true,
            requires: &[],
            provides: &[],
            features: &[],
        }
    }

    fn routes(&self) -> Router<AppState> {
        Router::new().route("/hello", get(|| async { "Hello from SVOD" }))
    }
}

struct ExampleProduct;

impl Product for ExampleProduct {
    fn id(&self) -> &'static str {
        "greeting"
    }

    fn name(&self) -> &'static str {
        "SVOD greeting example"
    }

    fn schema(&self) -> ObjectSchema {
        ObjectSchema {
            product: self.id(),
            object_types: vec![],
            groups: vec![],
            fields: vec![],
        }
    }

    fn role_model(&self) -> RoleModel {
        RoleModel {
            roles: vec![],
            anonymous: "guest",
            default: "guest",
        }
    }

    fn storage_mode(&self) -> StorageMode {
        StorageMode::HostManaged
    }

    fn plugins(&self) -> Vec<Box<dyn Plugin>> {
        // Cargo features expose these types; this method actually registers them.
        vec![Box::new(GreetingPlugin), Box::new(PlatformApiPlugin)]
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    runtime::configure()?;
    let cfg = Config::from_env("greeting")?;
    anyhow::ensure!(!cfg.prod_mode, "the example is for development only");
    anyhow::ensure!(
        cfg.database_url.is_none(),
        "unset DATABASE_URL for this example"
    );
    anyhow::ensure!(
        cfg.bind_addr.ip().is_loopback(),
        "bind to loopback for this example"
    );
    let (app, addr) = svod::host::build_app(
        cfg,
        &ExampleProduct,
        env!("CARGO_PKG_VERSION"),
        None,
        utoipa::openapi::OpenApiBuilder::new().build(),
    )
    .await?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
