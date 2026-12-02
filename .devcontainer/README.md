# Dev container

`devcontainer.json` + `compose.yaml` define the development environment for the
talk demo: an `app` service with the Rust toolchain, Dioxus CLI, Android SDK/NDK,
GitHub CLI, PostgreSQL client, Poppler's `pdftotext`, cfssl, Node.js and Claude
Code, plus Postgres and a test-mode Rauthy OIDC provider. GitHub CLI is installed
from GitHub's official APT repository; credentials are not baked into the image.

## Services

| Service | Image | Port | Purpose |
|---------|-------|------|---------|
| `app` | built from `.devcontainer/Dockerfile` | `8080` | Workspace, Rust/Dioxus toolchain, Android SDK |
| `db` | `postgres:18` | `5432` | Demo database (`demo` / `demo` / `demo`) |
| `rauthy` | `ghcr.io/sebadob/rauthy:0.37.2` | `8443` | Test-mode OIDC provider |

`app` waits for `db` to be healthy and for `rauthy` to start. It receives these
environment variables:

```text
DATABASE_URL=postgres://demo:demo@db:5432/demo
OIDC_ISSUER=https://rauthy.localhost:8443/auth/v1/
OIDC_CLIENT_ID=demo
OIDC_REDIRECT_URL=http://localhost:8080/auth/callback
OIDC_INSECURE_TLS=true
```

Rauthy runs with `LOCAL_TEST=true` and loads its bootstrap data from
`rauthy/bootstrap/` (user and OIDC client). The browser resolves
`rauthy.localhost` to `127.0.0.1`; containers resolve it through the Compose
network alias of the same name, so both sides of the OIDC flow use one issuer.
`OIDC_INSECURE_TLS` accepts Rauthy's self-signed certificate and is for local
development only.

The admin UI is at <https://rauthy.localhost:8443/auth/v1/admin>. Log in with
`admin@localhost` / `admin`; `BOOTSTRAP_ADMIN_PASSWORD_PLAIN` sets that password
when Rauthy initializes an empty database. `LOCAL_TEST=true` disables forced MFA
for the admin account. These credentials are development-only.

The forwarded ports are declared in `devcontainer.json`: `8080` (app), `5432`
(Postgres) and `8443` (Rauthy).

## Volumes

| Volume | Mount | Contents |
|--------|-------|----------|
| `cargo-registry` | `/usr/local/cargo/registry` | Cargo registry cache |
| `cargo-git` | `/usr/local/cargo/git` | Cargo git dependencies |
| `target-cache` | `/workspaces/webapps-with-dioxus-and-axum/target` | Build artifacts |
| `db-data` | `/var/lib/postgresql` | Postgres data |
| `rauthy-data` | `/app/data` | Rauthy data |

The repository is bind-mounted at `/workspaces/webapps-with-dioxus-and-axum`.
The ignored `certs/` directory is also mounted read-only at `/certs`; nothing in
the current configuration consumes it.

`target/` is pre-created on the host by `initializeCommand` before Docker
starts. Without it, Docker creates the named-volume mountpoint as `root`, and
host tooling cannot write to `target/`.

## Docker-in-Docker

The `app` container runs its own Docker daemon, installed by the
`ghcr.io/devcontainers/features/docker-in-docker:4` feature. The host Docker
socket is deliberately **not** mounted: the `docker/` stack builds from
`context: ..` and bind-mounts repository files, and those paths resolve against
the daemon's filesystem. A nested daemon sees
`/workspaces/webapps-with-dioxus-and-axum`; the host daemon would not.

```sh
cd docker
docker compose up -d --build
```

`docker/compose.yaml` defines an alternative `postgres:18` database on port
`5432` and a test-mode Rauthy on port `8443`, mirroring the devcontainer
services. Ports published by that stack bind inside the dev container, so reach
them at `localhost:<port>` from a dev container terminal. They are not published
on the host.

Pulled images and container layers are cached in the feature's volumes
(`dind-var-lib-docker-${devcontainerId}`, `dind-var-lib-containerd-${devcontainerId}`),
so they survive container rebuilds.

### Security

`privileged: true` is required by Docker-in-Docker: `dockerd` needs full
device, cgroup and iptables access. That is root-equivalent on the host.
Mounting the host socket instead would be equally root-equivalent while
breaking the `docker/` stack. Treat the dev container as trusted as the host.

## Lifecycle scripts

| Script | Runs as | Purpose |
|--------|---------|---------|
| `post-create.sh` | `postCreateCommand` | Starts the ADB server |
| `post-start.sh` | `postStartCommand` | Fallback start for `dockerd` when the runtime ignores the feature entrypoint; idempotent |
| `initilize.sh` | `initializeCommand` (host) | Ensures host bind-mount sources and the `target/` mountpoint exist before Docker starts |

## Resetting the environment

After changing `.devcontainer/compose.yaml`, rebuild/reopen the devcontainer so
the new services start.

To reset the database and Rauthy bootstrap, remove the Compose volumes from the
repository root and reopen the devcontainer:

```sh
docker compose -f .devcontainer/compose.yaml down -v
```

**This removes all named volumes for this devcontainer Compose project**, not
only PostgreSQL and Rauthy data; the Cargo registry/git caches and `target/`
are removed too. Do not use this command if you need to keep that data.
