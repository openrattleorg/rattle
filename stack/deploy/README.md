# deploy

Deploy files for common container hosts, written from one description of the app: Fly.io's `fly.toml`, a Cloud Run service, an Azure Container Apps app, an Amazon ECS template, an Oracle Cloud container instance, Cloudflare Containers with the Worker in front, and a Kubernetes Deployment with its Service. It also writes a whole setup on AWS or Google Cloud, with a database and a bucket. Pair it with the image from [`cloud`](../cloud/README.md). Issue: [#286](https://github.com/openrattleorg/rattle/issues/286).

Set `STACK_OUT` first. Without it, `test.sh` builds into a new temporary folder, and `$STACK_OUT/deploy` is not found.

```sh
export STACK_OUT="$PWD/out"
stack/test.sh deploy                       # builds $STACK_OUT/deploy too
$STACK_OUT/deploy fly notes ghcr.io/you/notes:1.0 > fly.toml && fly deploy
$STACK_OUT/deploy cloud-run notes ghcr.io/you/notes:1.0 > service.yaml && gcloud run services replace service.yaml
$STACK_OUT/deploy container-apps notes ghcr.io/you/notes:1.0 > app.yaml && az containerapp create --name notes --resource-group GROUP --environment ENVIRONMENT --yaml app.yaml
$STACK_OUT/deploy ecs notes ghcr.io/you/notes:1.0 > template.yaml && aws cloudformation deploy --stack-name notes --template-file template.yaml --capabilities CAPABILITY_IAM --region us-east-1
$STACK_OUT/deploy container-instances notes ghcr.io/you/notes:1.0 > instance.json && oci container-instances container-instance create --from-json file://instance.json --compartment-id COMPARTMENT --availability-domain DOMAIN --vnics '[{"subnetId": "SUBNET"}]' --region eu-frankfurt-1
$STACK_OUT/deploy cloudflare-containers notes registry.cloudflare.com/ACCOUNT/notes@sha256:DIGEST > wrangler.json && $STACK_OUT/deploy cloudflare-containers-worker notes registry.cloudflare.com/ACCOUNT/notes@sha256:DIGEST > index.js && npx wrangler deploy
$STACK_OUT/deploy kubernetes notes ghcr.io/you/notes:1.0 | kubectl apply -f -
$STACK_OUT/deploy aws-setup notes ghcr.io/you/notes:1.0 > main.tf && tofu init && tofu apply -var region=eu-central-1
$STACK_OUT/deploy google-setup notes ghcr.io/you/notes:1.0 > main.tf && tofu init && tofu apply -var project=PROJECT -var region=europe-west4
```

From code, set more than the defaults (port 8080, `/health`, 256 MB, one to three instances):

```rust
use deploy::{cloud_run, fly, App};
let app = App::new("notes", "ghcr.io/you/notes:1.0")?.instances(0, 5)?.region("ams")?;
std::fs::write("fly.toml", fly::fly_toml(&app))?;
// Each host has its own names for regions: this is Cloud Run's in the Netherlands.
let app = app.region("europe-west4")?;
std::fs::write("service.yaml", cloud_run::service_yaml(&app))?;
```

The public `cloud_run::service_yaml(&app)` function generates the Cloud Run service YAML from `App` (image, region, port, health path, memory and instance limits), without including a secret.

On Amazon ECS and Oracle Cloud the region is a flag of the command, and on Azure the environment has it, so `region` is not in the file. These writers give an error when the app asks for more than the host has:

- **Azure Container Apps** (`container_apps::app_yaml`): one app, reachable over HTTPS. The memory goes up to the next size of the consumption plan, at most 8 GB, and at most 1,000 instances run.
- **Amazon ECS** (`ecs::template_yaml`): an Express service on Fargate, with a load balancer, an HTTPS address and scaling. It needs the default VPC of the region. The memory goes up to the next size that Fargate has, at most 60 GB, and at least one task always runs. The template makes the two roles that ECS needs, so the command asks for `CAPABILITY_IAM`.
- **Oracle Cloud** (`container_instances::instance_json`): one container instance with one x86-64 OCPU and whole GB of memory, at most 64. It does not scale, so `max` is not used and a `min` above 1 is refused. It has no HTTPS of its own: put a load balancer in front.

## Cloudflare Containers

A container there has no address of its own. A Durable Object holds it, and a small Worker sends each request to one of them, so there are two files: `cloudflare::wrangler_json` and `cloudflare::worker_js`.

- **The image** has to be in Cloudflare's own registry, for linux/amd64, and is named by its digest. `npx wrangler containers push notes:1.0` puts one there, and `docker inspect --format '{{json .RepoDigests}}'` with the name it got tells the digest. Any other name is refused, as Cloudflare would refuse it.
- **Nothing runs without a request.** So `min` has to be 0. A container without a request for ten minutes is stopped, and its disk is empty when it starts again.
- **At most `max` containers run**, and each request goes to one of them at random. A person's next request can meet another one: keep sessions and data outside, in a database, or set `max` to 1.
- **The size** is the smallest of Cloudflare's six that has the memory, at most 12 GB. The Worker chooses it.
- **The first request waits** until the health path answers 200. After 30 seconds the container is stopped and the answer is 503. The health is asked for at a start and after a lost connection, not all the time.
- **A new version takes over with the next request.** A deploy leaves a running container as it is. The Worker sees that its image is the older one, sends it SIGTERM, gives it 30 seconds to end, and starts the new one. That request waits meanwhile.
- **A request is never sent twice.** If the app breaks off, the client gets 502, since the app may have acted on it already.
- **The Worker's variables and secrets are the app's.** `npx wrangler secret put DATABASE_URL` is enough. `PORT` is always the one of the file.
- **Plain HTTP is sent to HTTPS.** `X-Forwarded-Proto` and `X-Forwarded-For` are written by the Worker, so the app may believe them: what a client sends in them is thrown away.

The files use the way of scheduling that Cloudflare calls `durable_object`, since it has marked the older one as deprecated and an app cannot change from one to the other. Nobody has deployed them to a real account yet.

## What each file does

| Each file | Why |
|---|---|
| Names the image, gives the app `PORT`, and probes the health path | The host only sends traffic to a healthy instance |
| Kubernetes and Oracle Cloud: non-root user 65534, read-only root, every capability dropped; Kubernetes also no service-account token | The host runs whatever the pod asks for, so the manifest asks for the least |
| Fly, Cloud Run and Amazon ECS: TLS ends in front; on the first two `min 0` lets them stop when idle | These hosts run the image's own user, which `cloud` makes non-root |
| A name, image, path or region that could break out of its place is refused | Nothing from a caller can add a key to the file |
| Every name, image, path and region is written in double quotes | YAML would read a bare `true`, `null` or `12345` as a boolean, null or number, and refuse a bare `-` or `x:` |

## A whole setup on Google Cloud

`google_setup::main_tf` writes one file for [OpenTofu](https://opentofu.org) or Terraform. It makes everything that a site with a database needs, in one project:

| Part | How it is set |
|---|---|
| The app on Cloud Run | Open to everybody, with the memory, port, health path and instances of the `App`. It runs as an account of its own |
| PostgreSQL 17 on Cloud SQL | No public address, TLS only, daily backups and point-in-time recovery |
| A bucket | It can't be made public. Only the app's account reads and writes it |
| A network | It joins the app and the database |

**There is no password.** The app signs in to the database and the bucket with a token of its account, which Google gives out on the machine itself. So neither the file nor the state that the tool keeps holds a secret. The app finds its way through these variables:

| Variable | What |
|---|---|
| `DATABASE_HOST`, `DATABASE_SERVER_NAME` | The address to connect to, and the name that its certificate has to carry |
| `DATABASE_ROOTS` | The certificates to trust for it, as PEM |
| `DATABASE_NAME`, `DATABASE_USER` | Take a token of the account as the password |
| `BUCKET` | The bucket's name |

- **It has not made a real setup yet.** CI lets OpenTofu check every resource and argument against Google's provider (`validate.sh`), which asks no cloud. If you run it, please say in [#1423](https://github.com/openrattleorg/rattle/issues/1423) what happened.
- It costs money from the first minute, the database most of all. `-var database_tier=...` chooses a smaller or a larger machine; the default has one processor and 3.75 GB.
- `tofu destroy` stops at the database and at a bucket that holds something. To delete them, turn off both protections of the database first and empty the bucket.
- The account may do everything in the app's own database, since the app makes its tables itself. The database holds nothing else.
- A name has at most 23 characters here, and the app at most 4 GB of memory. More is refused.
- The state of the tool stays on your disk. Put it in a [backend](https://opentofu.org/docs/language/settings/backends/configuration/) when more than one person works on the setup.

## A whole setup on AWS

`aws_setup::main_tf` writes the same for AWS, in one region of an account:

| Part | How it is set |
|---|---|
| The app on Amazon ECS | An Express service on Fargate as above, behind a load balancer with an HTTPS address. At least one instance always runs |
| PostgreSQL 17 on Amazon RDS | No public address, encrypted, TLS only, daily backups that are kept for a week. Only the app gets in |
| A bucket | It can't be made public |
| A network | The app's part reaches the internet, the database's part doesn't |
| A role for the app | It may use this bucket and read this password, and nothing else |

**The password is in neither the file nor the state.** AWS makes it, keeps it in Secrets Manager and changes it every week. The variables are those of Google Cloud, with these differences:

| Variable | What |
|---|---|
| `DATABASE_HOST` | A name, which the certificate carries. So there is no `DATABASE_SERVER_NAME` |
| `DATABASE_PASSWORD_SECRET` | The name of the secret with the password. Read it from Secrets Manager for each new connection, since it changes |
| `AWS_REGION` | The region, for signing requests |

- **It has not made a real setup yet** either. The same check runs in CI.
- **The app gets its role's keys with one call**, `Credentials::of_task_role(None)` of [`object-store`](../object-store/README.md): it finds the address that ECS sets, and renews the keys. Its `Store` and `secret_store::aws` sign with them. This has never run on ECS.
- It costs money from the first minute. `-var database_class=...` chooses another machine for the database; the default is the smallest.
- `tofu destroy` stops at the database and at a bucket that holds something. Even without its protection, the database leaves a last snapshot behind.
- A name has at most 44 characters here and no two `-` in a row, and the app at most 60 GB of memory.
- Only regions of the commercial cloud work.

No file here ever holds a secret. Keep secrets in the host (`fly secrets`, Secret Manager, `wrangler secret put`, a Kubernetes Secret).

## Run the tests

```sh
stack/test.sh deploy
stack/deploy/validate.sh $STACK_OUT/deploy   # needs OpenTofu
```

The Worker for Cloudflare ran in `workerd`, Cloudflare's own runtime, with a stand-in for the container, when it was written in December 2026. That check is not in this repository, and CI has no `workerd`: the tests here compare the text of the two files.
