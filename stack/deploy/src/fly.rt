//! Fly.io: `fly.toml`.
//!
//! Owns: the `fly.toml` text. Fly runs the image as it is built, so the
//! non-root user and read-only disk come from the image (`cloud`).

use crate::App;

/// `fly.toml` for `app`: the image, `PORT`, an HTTP service that forces
/// HTTPS, a health check and the instance limits.
pub fn fly_toml(app: &App) -> String {
    let stop = if app.min == 0 { "\"stop\"" } else { "\"off\"" };
    format!(
        "app = \"{name}\"\nprimary_region = \"{region}\"\n\n\
         [build]\n  image = \"{image}\"\n\n\
         [env]\n  PORT = \"{port}\"\n\n\
         [http_service]\n  internal_port = {port}\n  force_https = true\n  auto_stop_machines = {stop}\n  auto_start_machines = true\n  min_machines_running = {min}\n\n\
         [http_service.concurrency]\n  type = \"requests\"\n  soft_limit = 200\n\n\
         [[http_service.checks]]\n  method = \"GET\"\n  path = \"{health}\"\n  interval = \"15s\"\n  timeout = \"2s\"\n  grace_period = \"5s\"\n\n\
         [[vm]]\n  memory = \"{mem}mb\"\n  cpus = 1\n",
        name = app.name,
        region = app.region,
        image = app.image,
        port = app.port,
        min = app.min,
        health = app.health,
        mem = app.memory_mb,
    )
}
