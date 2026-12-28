//! Kubernetes: a Deployment and its Service, for `kubectl apply -f`.
//!
//! Owns: the manifest. Kubernetes runs whatever user the pod asks for, so
//! the manifest itself asks for no root, no privilege escalation, every
//! capability dropped and a read-only root file system.

use crate::App;

/// The Deployment (`min` replicas, at least one) and a ClusterIP Service on
/// port 80 for `app`, with readiness and liveness probes on the health
/// path. Put an Ingress or Gateway in front for TLS.
pub fn manifest_yaml(app: &App) -> String {
    format!(
        "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: \"{name}\"\n  labels:\n    app: \"{name}\"\n\
         spec:\n  replicas: {replicas}\n  selector:\n    matchLabels:\n      app: \"{name}\"\n\
         \x20 template:\n    metadata:\n      labels:\n        app: \"{name}\"\n    spec:\n      automountServiceAccountToken: false\n\
         \x20     securityContext:\n        runAsNonRoot: true\n        runAsUser: 65534\n        runAsGroup: 65534\n        seccompProfile:\n          type: RuntimeDefault\n\
         \x20     containers:\n      - name: \"{name}\"\n        image: \"{image}\"\n        env:\n        - name: PORT\n          value: \"{port}\"\n        ports:\n        - containerPort: {port}\n\
         \x20       securityContext:\n          allowPrivilegeEscalation: false\n          readOnlyRootFilesystem: true\n          capabilities:\n            drop: [\"ALL\"]\n\
         \x20       resources:\n          requests:\n            memory: {mem}Mi\n          limits:\n            memory: {mem}Mi\n\
         \x20       readinessProbe:\n          httpGet:\n            path: \"{health}\"\n            port: {port}\n          periodSeconds: 5\n\
         \x20       livenessProbe:\n          httpGet:\n            path: \"{health}\"\n            port: {port}\n          periodSeconds: 15\n\
         ---\napiVersion: v1\nkind: Service\nmetadata:\n  name: \"{name}\"\nspec:\n  selector:\n    app: \"{name}\"\n  ports:\n  - port: 80\n    targetPort: {port}\n",
        name = app.name,
        replicas = app.min.max(1),
        image = app.image,
        port = app.port,
        mem = app.memory_mb,
        health = app.health,
    )
}
