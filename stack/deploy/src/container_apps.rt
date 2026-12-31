//! Azure Container Apps: the YAML of an app, for `az containerapp create
//! --yaml`.
//!
//! Owns: that YAML. The name of the app, its resource group and its
//! environment, which also gives the region, are flags of the command, so
//! `region` isn't written here. Azure has its own rules for an app's name,
//! which this doesn't check.

use crate::{App, DeployError};

/// The most replicas that Azure runs of one revision.
const MAX_REPLICAS: u32 = 1000;

/// The most memory of the consumption plan, in steps of 512 MB, each of which
/// comes with a quarter of a vCPU: 8 GB and 4 vCPU.
const MAX_STEPS: u32 = 16;

/// The app, reachable over HTTPS, with the image, its port, the instance
/// limits, a startup and a liveness probe on the health path, and the
/// smallest of the consumption plan's sizes that has the memory. Refused when
/// the app asks for more memory or instances than Azure gives.
pub fn app_yaml(app: &App) -> Result<String, DeployError> {
    let steps = app.memory_mb.div_ceil(512);
    if steps > MAX_STEPS {
        return Err(DeployError::BadNumber("memory"));
    }
    if app.max > MAX_REPLICAS {
        return Err(DeployError::BadNumber("instances"));
    }
    Ok(format!(
        "properties:\n  configuration:\n    ingress:\n      external: true\n      targetPort: {port}\n\
         \x20 template:\n    containers:\n    - name: \"{name}\"\n      image: \"{image}\"\n\
         \x20     env:\n      - name: \"PORT\"\n        value: \"{port}\"\n\
         \x20     resources:\n        cpu: {cpu}.{hundredths:02}\n        memory: \"{gib}.{tenths}Gi\"\n\
         \x20     probes:\n      - type: Startup\n        httpGet:\n          path: \"{health}\"\n          port: {port}\n\
         \x20       periodSeconds: 3\n        failureThreshold: 10\n\
         \x20     - type: Liveness\n        httpGet:\n          path: \"{health}\"\n          port: {port}\n\
         \x20       periodSeconds: 15\n\
         \x20   scale:\n      minReplicas: {min}\n      maxReplicas: {max}\n",
        name = app.name,
        image = app.image,
        port = app.port,
        health = app.health,
        cpu = steps / 4,
        hundredths = steps % 4 * 25,
        gib = steps / 2,
        tenths = steps % 2 * 5,
        min = app.min,
        max = app.max,
    ))
}
