//! Google Cloud Run: a Knative service, for `gcloud run services replace`.
//!
//! Owns: the service YAML. Cloud Run sets `PORT` from `containerPort`
//! itself, ends TLS in front and runs the image's own user.

use crate::App;

/// The Cloud Run service for `app`: the image, its port, memory, the
/// instance limits and a startup and liveness probe on the health path.
pub fn service_yaml(app: &App) -> String {
    format!(
        "apiVersion: serving.knative.dev/v1\nkind: Service\nmetadata:\n  name: \"{name}\"\n  labels:\n    cloud.googleapis.com/location: \"{region}\"\n\
         spec:\n  template:\n    metadata:\n      annotations:\n        autoscaling.knative.dev/minScale: \"{min}\"\n        autoscaling.knative.dev/maxScale: \"{max}\"\n\
         \x20   spec:\n      containerConcurrency: 80\n      containers:\n      - image: \"{image}\"\n        ports:\n        - containerPort: {port}\n\
         \x20       resources:\n          limits:\n            memory: {mem}Mi\n            cpu: \"1\"\n\
         \x20       startupProbe:\n          httpGet:\n            path: \"{health}\"\n          periodSeconds: 2\n          failureThreshold: 15\n\
         \x20       livenessProbe:\n          httpGet:\n            path: \"{health}\"\n          periodSeconds: 15\n",
        name = app.name,
        region = app.region,
        min = app.min,
        max = app.max,
        image = app.image,
        port = app.port,
        mem = app.memory_mb,
        health = app.health,
    )
}
