# SVOD Platform

One Rust dependency for the [SVOD](https://github.com/svod-platform) platform. Select the components your product needs with Cargo features, and keep the original crates, types, and independently versioned plugin contracts behind a consistent module namespace.

**Package:** `svod-platform` · **Rust library:** `svod`

## Select your components

Once the package and its dependencies are released to crates.io, a product's manifest can use:

```toml
[dependencies]
svod = { package = "svod-platform", version = "0.1", features = ["host", "settings", "auth", "platform-api"] }
```

The example shows the intended registry installation interface; use the [source checkout guide](docs/guide.md#source-development) when working before registry publication or against coordinated development revisions.

```rust
use svod::kernel::plugin::Plugin;
use svod::plugins::{
    auth::{AuthPlugin, PasswordPlugin},
    platform_api::PlatformApiPlugin,
    settings::SettingsPlugin,
};

fn plugins() -> Vec<Box<dyn Plugin>> {
    vec![
        Box::new(SettingsPlugin::core()),
        Box::new(AuthPlugin::core()),
        Box::new(PasswordPlugin),
        Box::new(PlatformApiPlugin),
    ]
}
```

This function belongs in a product's `Product::plugins()` implementation. Features compile and re-export the components; the product explicitly registers the instances and chooses their runtime configuration. This is a composition fragment, not a complete authentication deployment.

For an integration process that only uses the dynamic plugin SDK, opt out of the default kernel feature:

```toml
svod = { package = "svod-platform", version = "0.1", default-features = false, features = ["sdk"] }
```

The SDK brings its protocol and trace-context support without compiling the kernel, host or static plugins.

## Features

| Feature group | Available components |
| --- | --- |
| Foundation (default) | `kernel`, `tracing` |
| HTTP application | `host`, `platform-api` |
| Authentication and authorization | `auth`, `rbac`, `audit` |
| Infrastructure | `settings`, `cache-redis`, `files-s3`, `jobs-pg`, `scheduler`, `observability` |
| Events and delivery | `eventbus`, `notifications`, `notifications-static-channels`, `event-notifications`, `sse` |
| Data and extensions | `catalog`, `graphql`, `history`, `i18n`, `plugin-host`, `plugin-host-providers`, `plugin-host-ui` |
| Development tools | `sdk`, `protocol`, `sdk-codegen` |
| All components | `full` |

For exact dependency relationships and module paths, see the [feature matrix and deployment guide](docs/guide.md). `full` is a compile-time convenience encompassing all 26 public SVOD component crates and their upstream optional Cargo features, not a production topology or a command to activate every runtime plugin.

## Run an example

After checking out the source repositories as siblings per the [guide](docs/guide.md#source-development), run the local, unauthenticated [minimal example](examples/minimal.rs) from this repository:

```sh
BIND_ADDR=127.0.0.1:8080 SEED_DEMO_DATA=false   cargo run --example minimal --features host,platform-api
```

Use a shell without `DATABASE_URL`, `PROD_MODE` or `REQUIRE_DATABASE` configured. In another shell:

```sh
curl -f http://127.0.0.1:8080/api/v1/hello
curl -f http://127.0.0.1:8080/api/v1/config
curl -f http://127.0.0.1:8080/readyz
```

The example registers a greeting plugin and SVOD's platform metadata API. It does not configure production authentication or storage.

## License

Licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for attribution.

Applications built on SVOD may optionally include the attribution **Powered by SVOD**.
