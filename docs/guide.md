# Feature selection and development

## Original crates, consistent import paths

The facade is a pure Rust re-export library. It does not create wrapper types, a second kernel, plugin classes of its own or a binary distribution. The original component crates retain their own versions and APIs.

`svod::host` is the HTTP host; `svod::plugins::host` is the dynamic plugin manager inside an application. Every static plugin lives under `svod::plugins`. SDK, protocol and code generation runtime are top-level modules.

## Feature matrix

The default feature set is `kernel` and `tracing`; `kernel` itself implies tracing, which is an actual kernel dependency. Use `default-features = false` for tool-only builds. Features are additive: combining two dependencies on the facade can unify their requested features in Cargo.

The "also exposes" column lists immediate facade feature edges (in addition to the selected module); inherited edges are applied transitively. The source path and compatible component version requirement are in [Cargo.toml](../Cargo.toml). The "register" column is the primary runtime plugin, not a comprehensive composition.

| Cargo feature | Rust module | Also exposes | Register explicitly, if needed |
| --- | --- | --- | --- |
| `kernel` | `svod::kernel` | tracing | Product contracts and ports |
| `tracing` | `svod::tracing` | — | Trace context, no plugin |
| `host` | `svod::host` | kernel | Host API; pass a Product |
| `auth` | `svod::plugins::auth` | kernel, settings | `AuthPlugin::core()` plus selected providers |
| `rbac` | `svod::plugins::rbac` | kernel, auth | `RbacPlugin::core()` |
| `audit` | `svod::plugins::audit` | kernel | `AuditPlugin` |
| `cache-redis` | `svod::plugins::cache_redis` | kernel | `CacheRedisPlugin::required()` or `optional()` |
| `files-s3` | `svod::plugins::files_s3` | kernel | `FilesS3Plugin` |
| `jobs-pg` | `svod::plugins::jobs_pg` | kernel | `JobsPgPlugin` |
| `scheduler` | `svod::plugins::scheduler` | kernel, jobs-pg | `JobSchedulerPlugin::new(schedules)` |
| `settings` | `svod::plugins::settings` | kernel | `SettingsPlugin::core()` |
| `observability` | `svod::plugins::observability` | kernel | `ObservabilityPlugin` |
| `eventbus` | `svod::plugins::eventbus` | kernel, jobs-pg | `EventBusPlugin::with_channel("product:events")` |
| `notifications` | `svod::plugins::notifications` | kernel | `NotificationsPlugin::core()` |
| `notifications-static-channels` | same notifications module | notifications; upstream static-channels | Web Push and Telegram delivery plugins |
| `event-notifications` | `svod::plugins::event_notifications` | kernel, auth, rbac, eventbus, notifications | `EventNotifications` |
| `sse` | `svod::plugins::sse` | kernel, auth, rbac, eventbus | `SsePlugin` |
| `plugin-host` | `svod::plugins::host` | kernel, rbac, auth, jobs-pg, eventbus, cache-redis, sdk, protocol | `PluginHost::core(root)` |
| `plugin-host-providers` | `svod::plugins::host::providers` | plugin-host, auth, notifications; upstream providers | `providers::plugins(prefix)` with explicit trusted bindings |
| `plugin-host-ui` | `svod::plugins::host_ui` | kernel, plugin-host, rbac | `PluginHostUi::new(project_css)` |
| `graphql` | `svod::plugins::graphql` | kernel, plugin-host, rbac | `GraphqlPlugin` |
| `history` | `svod::plugins::history` | kernel, plugin-host, rbac, jobs-pg | `HistoryPlugin::core()` |
| `catalog` | `svod::plugins::catalog` | kernel | `CatalogPlugin::core()` |
| `platform-api` | `svod::plugins::platform_api` | kernel | `PlatformApiPlugin` |
| `i18n` | `svod::plugins::i18n` | kernel | `I18nPlugin` |
| `sdk` | `svod::sdk` | protocol, tracing | Dynamic plugin SDK (no static plugin) |
| `protocol` | `svod::protocol` | — | RPC protocol (no static plugin) |
| `sdk-codegen` | `svod::sdk_codegen` | — | OpenAPI client runtime (no static plugin) |
| `full` | all above | all above | Explicitly compose only what your product uses |

The facade exposes standard providers for runtime-required ports: for example, enabling `auth` also exposes settings, and enabling `plugin-host` exposes the standard service stack. A product can still provide custom port implementations where the original contracts permit them. No provider is registered simply because its crate has been compiled. In particular, the event bus directly depends on the cache-Redis crate but does not enable the separate facade `cache-redis` feature; select it if your product also registers the cache/quota provider. The i18n crate has an internal dependency on the dynamic host for integration catalogs; it does not activate the facade `plugin-host` feature or its standard provider closure. Explicitly enable that feature when composing dynamic integrations.

### Optional capabilities

- The auth crate does not split its providers into Cargo features. The `auth` facade feature exposes `AuthPlugin`, `PasswordPlugin`, `TotpPlugin`, `OidcPlugin`, `ApiTokenPlugin`, `OAuthPlugin` and `GeoIpPlugin`. Select them individually in `Product::plugins()`; TOTP declares a password-plugin dependency, and OAuth requires the API-token plugin. Separate facade flags would not actually reduce the upstream crate's compilation footprint.
- `notifications` opts out of the upstream default `static-channels` feature. Email delivery types remain available, but registering the email delivery plugin requires the appropriate runtime ports. `notifications-static-channels` activates the real upstream Cargo feature for Web Push and Telegram. It does not supply credentials or register the delivery channels.
- `plugin-host-providers` activates the dynamic host's real `providers` Cargo feature. These adapters require deliberately configured trusted connections; enabling the feature alone is not permission to invoke them.
- Other optional runtime modules, including settings environment/admin modules, RBAC directory/scope extensions, catalog extensions, history archival/blob support, and static GraphQL sources, remain accessible through their owning crate feature. Check the original plugin docs before registering them.
- The Ruby OpenAPI generator is maintained in [svod-plugin-sdk-codegen](https://github.com/svod-platform/svod-plugin-sdk-codegen); the facade re-exports its Rust runtime, not a generator command. Existing generated modules import `svod_plugin_sdk_codegen` by name. When using the facade, add an alias inside their containing module:

```rust,ignore
mod provider {
    use svod::sdk_codegen as svod_plugin_sdk_codegen;
    include!("provider_sdk.inc");
}
```

The generated module still needs the applicable direct `serde` and `serde_json` dependencies, and a transport implementation. Alternatively, depend on the original codegen runtime crate, matching the same compatible version.

## Compile-time features and runtime composition

```mermaid
flowchart TD
    Manifest[Product Cargo features] --> Types[Selected original crate APIs]
    Types --> Product[Product::plugins]
    Config[Environment and settings] --> Registry[Host registry and startup checks]
    Product --> Registry
    Registry --> Services[Running application and enabled plugin ports]
```

Cargo resolves package dependencies; `PluginRegistry` separately validates runtime plugin IDs, compatibility and required/provided ports. Selecting a compiled crate does not instantiate it. For example, a product registering SSE needs the event bus, auth and RBAC plugin instances (and their own prerequisites); choosing `features = ["sse"]` only exposes those APIs.

Typical mandatory runtime dependencies with standard providers:

| Running plugin | Standard composition / storage requirement |
| --- | --- |
| Auth | `HostStorage` and `SettingsRepo` (normally settings core); choose an interactive or API auth mechanism deliberately |
| RBAC | PostgreSQL and Session (normally auth core), product role model and registered permissions |
| Event bus | PostgreSQL outbox and JobQueue (jobs-pg); Redis distribution is optional and depends on deployment configuration |
| Scheduler | jobs-pg and PgJobQueue; configure process role and schedule definitions |
| Event notifications | EventBus, notifications, RBAC, UserRepo/Session, role model and storage |
| SSE | EventBus, auth sessions and RBAC |
| Dynamic plugin host | RBAC, HostStorage, Session, EventBus, JobQueue, TrackedJobs, Directory and Quotas (standard auth, jobs-pg, eventbus and Redis providers). Use PostgreSQL and configure Redis if using its standard quota provider. |
| Dynamic UI host | Dynamic plugin host and QueryRegistry |
| GraphQL | Dynamic plugin host, RBAC and query registry |
| History | Dynamic plugin host, RBAC, JobQueue and PostgreSQL |

The table shows critical requirements, not every port supplied by the kernel or host. Application-specific runtime extensions may require extra services. Use one consistent dependency graph, explicitly register providers before consumers where upstream code requires ordering, validate at startup and test with the real storage services.

Start with [the host integration guide](https://github.com/svod-platform/svod-host), the [kernel](https://github.com/svod-platform/svod-kernel) and the [public component index](https://github.com/svod-platform). Follow each component's configuration and security documentation for production. Do not equate the kernel's guest identity with permission, or disable authorization to make a product start.

## Source development

The component manifests currently use sibling paths together with version requirements. Cargo may resolve optional dependencies while constructing a source lockfile, so check out all public sibling source repositories for facade development, even when compiling only one feature. The nested `svod-relational` crate is included in the GraphQL repository.

From an empty directory:

```sh
for repo in \
  svod-tracing svod-kernel svod-host \
  svod-plugin-auth svod-plugin-rbac svod-plugin-audit \
  svod-plugin-cache-redis svod-plugin-files-s3 svod-plugin-jobs-pg \
  svod-plugin-scheduler svod-plugin-settings svod-plugin-observability \
  svod-plugin-eventbus svod-plugin-event-notifications svod-plugin-notifications svod-plugin-sse \
  svod-plugin-graphql svod-plugin-history svod-plugin-catalog svod-plugin-platform-api svod-plugin-i18n \
  svod-plugin-host svod-plugin-host-ui \
  svod-plugin-sdk svod-plugin-protocol svod-plugin-sdk-codegen \
  svod-platform
do
  git clone "https://github.com/svod-platform/${repo}.git"
done
cd svod-platform
```

For repeatable builds, check out a known compatible commit of every repository and record individual SHAs rather than assuming synchronized releases. Use a current stable Rust edition-2024 toolchain. On Debian/Ubuntu, install the compiler and native development tools needed by the selected components (for a full build: `build-essential`, `cmake`, `pkg-config`, `libpq-dev`, `protobuf-compiler`). The gRPC protocol needs a working `protoc`; build and native tool requirements can also depend on third-party crate versions and target.

A product using the source checkout adds the facade by path:

```toml
svod = { package = "svod-platform", path = "../svod-platform", features = ["host", "platform-api"] }
```

From the facade repository, check the feature configurations:

```sh
cargo check --lib --no-default-features
cargo check --lib
cargo check --lib --no-default-features --features sdk
cargo check --lib --no-default-features --features sdk-codegen
cargo check --all-targets --all-features
cargo test --all-features
```

The [example](../examples/minimal.rs) and [re-export tests](../tests/reexports.rs) exercise type identity and compile-time selection without starting external infrastructure. Provider integration tests belong in the original crates and in the product.

## Independent releases

The facade version represents its own re-export API and feature graph, not the kernel's version or a global SVOD version. Keep compatible Cargo version ranges pointing to each component. A compatible upstream patch can be resolved by a consumer's lockfile update without a new facade release. Changes that require a new minimum version, a breaking component range, a changed re-export or feature graph require evaluating and updating the facade. When a contract changes, determine affected dependents from their Cargo and runtime plugin manifests; release only affected crates, in dependency order. Do not automatically bump all components together.

## Pin or override an individual component

Cargo features are additive names, not parameterized version selections. The facade declares the supported version range for each component. Once the registry releases are available, a downstream product can constrain a specific compatible component without changing the others:

```toml
[dependencies]
svod = { package = "svod-platform", version = "0.1", features = ["auth"] }
svod-plugin-auth = "=0.5.1"
```

The example version is illustrative, not a claim that it has been published. The direct dependency constrains the registry resolution to that version when it satisfies all compatible ranges. For an application, normally keep a committed `Cargo.lock` and update a single component with `cargo update -p svod-plugin-auth --precise 0.5.1`.

To test a local alternative for a registry component, declare the patch at the root of your product's Cargo workspace:

```toml
[patch.crates-io]
svod-plugin-auth = { path = "../svod-plugin-auth" }
# Or temporarily replace the shared kernel for all compatible consumers:
svod-kernel = { path = "../svod-kernel" }
```

Keep each checkout's `package.version` compatible with the selected ranges and update the corresponding lockfile entry if Cargo does not select the local candidate. This changes registry resolution across the workspace, including transitive dependencies; it does not override an existing direct local path dependency. When working entirely from source using the sibling-path facade, change the relevant sibling checkout instead. A breaking version range (for example auth 0.6 when the facade requires 0.5) requires updating the facade and any other incompatible consumers.

Once the components are available in the registry, Cargo's package normalization replaces local path references with the corresponding registry version constraints. Publish prerequisite crates before dependents and verify a clean registry-only consumer build. Avoid mixing a registry facade with direct Git or local-path versions of the same kernel in one product: those sources can give incompatible duplicate types even when version numbers match. Select one source consistently (or use a coordinated Cargo patch) and inspect `cargo tree -i svod-kernel` and `cargo tree -d` for duplicate instances.

For application deployments, check in the product's lockfile and validate the selected runtime plugin manifests, ports, API compatibility and migrations before rolling out an update.
