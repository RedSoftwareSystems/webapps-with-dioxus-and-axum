FROM mcr.microsoft.com/devcontainers/base:ubuntu-24.04

ARG DEBIAN_FRONTEND=noninteractive

# GitHub CLI's official APT repository; verify its keyring against upstream's SHA256.
RUN mkdir -p -m 755 /etc/apt/keyrings \
    && curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg -o /etc/apt/keyrings/githubcli-archive-keyring.gpg \
    && echo "6084d5d7bd8e288441e0e94fc6275570895da18e6751f70f057485dc2d1a811b  /etc/apt/keyrings/githubcli-archive-keyring.gpg" | sha256sum -c - \
    && chmod go+r /etc/apt/keyrings/githubcli-archive-keyring.gpg \
    && echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" > /etc/apt/sources.list.d/github-cli.list

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
    build-essential \
    ca-certificates \
    curl \
    gh \
    libasound2-dev \
    libayatana-appindicator3-dev \
    libclang-dev \
    libgtk-3-dev \
    libjavascriptcoregtk-4.1-dev \
    libpcsclite-dev \
    libssl-dev \
    libsoup-3.0-dev \
    libwebkit2gtk-4.1-dev \
    openjdk-17-jdk-headless \
    opensc \
    p11-kit \
    pkg-config \
    poppler-utils \
    postgresql-client \
    softhsm2 \
    unzip \
    xdg-utils \
    nodejs npm \
    zsh \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

# ── cfssl ─────────────────────────────────────────────────────────────────────
# Pinned release binaries; checksums are the published values for v1.6.5. Bump
# the version and all three checksums together.
ARG CFSSL_VERSION=1.6.5
RUN arch="$(dpkg --print-architecture)" \
    && case "${arch}" in \
    amd64) cfssl_sum="ff4d3a1387ea3e1ee74f4bb8e5ffe9cbab5bee43c710333c206d14199543ebdf"; cfssljson_sum="09fbcb7a3b3d6394936ea61eabff1e8a59a8ac3b528deeb14cf66cdbbe9a534f"; cfssl_certinfo_sum="ebe7cd2d6ad33930fa0db292312ef0acf8ec0e359bc73d4ed8ae7290bd47c955" ;; \
    arm64) cfssl_sum="bc1a0b3a33ab415f3532af1d52cad7c9feec0156df2069f1cbbb64255485f108"; cfssljson_sum="a389793bc2376116fe2fff996b4a2f772a59a4f65048a5cfb4789b2c0ea4a7c9"; cfssl_certinfo_sum="6875d421af4a0b94c5f996300697ccfb5cbde24d56698b8c9363fdeb2c2febb3" ;; \
    *) echo "unsupported architecture: ${arch}" >&2; exit 1 ;; \
    esac \
    && curl -fsSL "https://github.com/cloudflare/cfssl/releases/download/v${CFSSL_VERSION}/cfssl_${CFSSL_VERSION}_linux_${arch}" -o /tmp/cfssl \
    && curl -fsSL "https://github.com/cloudflare/cfssl/releases/download/v${CFSSL_VERSION}/cfssljson_${CFSSL_VERSION}_linux_${arch}" -o /tmp/cfssljson \
    && curl -fsSL "https://github.com/cloudflare/cfssl/releases/download/v${CFSSL_VERSION}/cfssl-certinfo_${CFSSL_VERSION}_linux_${arch}" -o /tmp/cfssl-certinfo \
    && echo "${cfssl_sum}  /tmp/cfssl" | sha256sum -c - \
    && echo "${cfssljson_sum}  /tmp/cfssljson" | sha256sum -c - \
    && echo "${cfssl_certinfo_sum}  /tmp/cfssl-certinfo" | sha256sum -c - \
    && install -m 0755 /tmp/cfssl /usr/local/bin/cfssl \
    && install -m 0755 /tmp/cfssljson /usr/local/bin/cfssljson \
    && install -m 0755 /tmp/cfssl-certinfo /usr/local/bin/cfssl-certinfo \
    && rm -f /tmp/cfssl /tmp/cfssljson /tmp/cfssl-certinfo \
    && cfssl version

# ── Rust (system-wide, matches containerEnv) ──────────────────────────────────
ENV RUSTUP_HOME="/usr/local/rustup" \
    CARGO_HOME="/usr/local/cargo"
ENV PATH="${CARGO_HOME}/bin:${PATH}"

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --no-modify-path --default-toolchain 1.95 \
    && rustup target add \
    wasm32-unknown-unknown \
    aarch64-linux-android \
    armv7-linux-androideabi \
    x86_64-linux-android \
    i686-linux-android \
    && rustup component add rustfmt clippy rust-src \
    && cargo install dioxus-cli --version '^0.7' --locked \
    && cargo install cargo-ndk --locked \
    && chmod -R a+w "${RUSTUP_HOME}" "${CARGO_HOME}"

RUN npm install -g @anthropic-ai/claude-code
# ── Android SDK (vscode user) ─────────────────────────────────────────────────
USER vscode

ENV ANDROID_HOME="/home/vscode/android-sdk" \
    ANDROID_SDK_ROOT="/home/vscode/android-sdk" \
    ANDROID_NDK_HOME="/home/vscode/android-sdk/ndk/27.2.12479018" \
    NDK_HOME="/home/vscode/android-sdk/ndk/27.2.12479018"
ENV PATH="${ANDROID_HOME}/cmdline-tools/latest/bin:${ANDROID_HOME}/platform-tools:${ANDROID_NDK_HOME}:${PATH}"

# ── Zsh and Oh My Zsh ─────────────────────────────────────────────────────────
# The devcontainers base image already includes Oh My Zsh for vscode, configured
# with the "devcontainers" theme. Make agnoster the default instead.
USER root
RUN chsh -s /usr/bin/zsh vscode \
    && sed -i 's/^ZSH_THEME=.*/ZSH_THEME="agnoster"/' /home/vscode/.zshrc \
    && grep -q '^ZSH_THEME="agnoster"' /home/vscode/.zshrc
USER vscode

ARG NDK_VERSION="27.2.12479018"
ARG CMDLINE_TOOLS_URL="https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip"

RUN mkdir -p "${ANDROID_HOME}/cmdline-tools" \
    && curl -sSfL "${CMDLINE_TOOLS_URL}" -o /tmp/cmdline-tools.zip \
    && unzip -q /tmp/cmdline-tools.zip -d "${ANDROID_HOME}/cmdline-tools" \
    && mv "${ANDROID_HOME}/cmdline-tools/cmdline-tools" "${ANDROID_HOME}/cmdline-tools/latest" \
    && rm /tmp/cmdline-tools.zip \
    && yes | sdkmanager --licenses > /dev/null 2>&1 || true \
    && sdkmanager \
    "platform-tools" \
    "platforms;android-35" \
    "build-tools;35.0.0" \
    "ndk;${NDK_VERSION}"
