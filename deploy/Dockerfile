# syntax=docker/dockerfile:1.20@sha256:26147acbda4f14c5add9946e2fd2ed543fc402884fd75146bd342a7f6271dc1d
#
# The one build file of Observatory (accepted choice 13 of
# wiki/decisions/install-and-claim-technical-choices.md). It makes three things:
#
# - the server image (the last stage, `server`, which a plain build makes): the program
#   observatory-server and the packaged web app, run as the user 65532 with no shell;
# - the static host tool `observatory` for Linux on x86-64 and on arm64 (the stage `tools`);
# - THIRD-PARTY-LICENCES.txt, the licence text of every crate compiled into the two programs, of
#   Rust's standard library and of musl, which both programs hold, of the fonts and of NSH, in the
#   image and beside the host tool. Its first lines say what it does not cover.
#
# Build it with deploy/build.sh, which passes the version and writes the files a person needs.
# By hand, from the repository's root:
#
#     docker build --file deploy/Dockerfile --build-arg VERSION=0.1.0 --tag observatory-server:0.1.0 .
#     docker build --file deploy/Dockerfile --build-arg VERSION=0.1.0 --target tools --output type=local,dest=target/deploy .
#
# Every base image is pinned by its tag and by the digest of its list for every platform, and
# every downloaded tool by its version and its checksum. Cargo runs with --locked, so the build
# uses exactly the crates of Cargo.lock. The programs are compiled on the machine's own
# processor for both targets, so a build for the other processor type needs no emulator and no
# cross-compiler: Rust's musl targets bring their own C library, and rust-lld, which ships with
# the toolchain, links them. No step takes a secret, and none is in any layer.
#
# The root .dockerignore lets only the files that the build needs into it.

# The version of Observatory, from [workspace.package] in Cargo.toml. deploy/build.sh passes it.
# The build stops when it is missing or differs from Cargo.toml.
ARG VERSION=""

# ---------------------------------------------------------------------------------------------
# toolchain: Rust at the version rust-toolchain.toml pins, with the two musl targets.
#
# rust:1.99.1-slim-trixie is the Rust project's own image with that version on Debian 13. It runs
# on the build machine's processor ($BUILDPLATFORM), never under an emulator.
FROM --platform=$BUILDPLATFORM rust:1.99.1-slim-trixie@sha256:f6c4a35d21dbb3c89d7a8d056c193e94fc09037f2b58dd858b09c39a47dd02d7 AS toolchain
WORKDIR /build
COPY rust-toolchain.toml ./
# rustup reads rust-toolchain.toml here and adds the components it names, once.
RUN set -eu; \
    pinned=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml); \
    found=$(rustc --version | cut -d ' ' -f 2); \
    if [ "$found" != "$pinned" ]; then \
      echo "error: rust-toolchain.toml pins Rust $pinned, and the image in deploy/Dockerfile has Rust $found; change the stage toolchain to the rust image of $pinned, pinned by its digest, then build again." >&2; \
      exit 1; \
    fi; \
    rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl

# ---------------------------------------------------------------------------------------------
# sources: the workspace and every crate that Cargo.lock names.
#
# The crates are downloaded from the manifests and the lock file alone, with empty sources in
# place, so that the download is a layer that a change of the sources does not repeat. A new crate
# of the workspace adds its Cargo.toml to the COPY below and its name to the loop; until it does,
# the offline build of the stage programs fails on its crates.
FROM toolchain AS sources
ARG VERSION
COPY Cargo.toml Cargo.lock ./
COPY crates/observatory-server/Cargo.toml crates/observatory-server/
COPY crates/observatory-cli/Cargo.toml crates/observatory-cli/
RUN set -eu; \
    version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml); \
    if [ "$VERSION" != "$version" ]; then \
      echo "error: the build was given the version \"$VERSION\", and Cargo.toml has $version; build with deploy/build.sh, or give --build-arg VERSION=$version." >&2; \
      exit 1; \
    fi; \
    for crate in observatory-server observatory-cli; do \
      mkdir -p "crates/$crate/src"; \
      touch "crates/$crate/src/lib.rs" "crates/$crate/src/main.rs"; \
    done; \
    cargo fetch --locked; \
    rm -r crates/observatory-server/src crates/observatory-cli/src
COPY crates ./crates

# ---------------------------------------------------------------------------------------------
# programs: observatory-server and observatory for Linux on x86-64 (amd64) and arm64, each one
# static file. Without the network: every crate is there from the stage sources.
FROM sources AS programs
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
# The cache keeps the compiled crates between builds; the programs are copied out of it.
RUN --network=none --mount=type=cache,id=observatory-deploy-target,target=/build/target \
    set -eu; \
    for pair in amd64:x86_64-unknown-linux-musl arm64:aarch64-unknown-linux-musl; do \
      arch=${pair%%:*}; target=${pair#*:}; \
      cargo build --locked --offline --release --target "$target" \
        --package observatory-server --package observatory-cli; \
      mkdir -p "/out/$arch"; \
      cp "target/$target/release/observatory-server" "target/$target/release/observatory" "/out/$arch/"; \
    done
# A static program has no program interpreter (INTERP) and needs no shared library (NEEDED).
# It then runs on any Linux of its processor type, and in an image without a C library.
RUN set -eu; \
    for program in /out/*/*; do \
      if readelf --program-headers --wide "$program" | grep -q INTERP \
        || readelf --dynamic --wide "$program" | grep -q NEEDED; then \
        echo "error: $program is not static; it must not need a program interpreter or a shared library." >&2; \
        exit 1; \
      fi; \
    done

# ---------------------------------------------------------------------------------------------
# nsh: the release of NSH that app/nsh.json names, for the build machine's processor. BuildKit
# checks each download against its pinned SHA-256, which the release publishes beside it
# (nsh-linux-<arch>.tar.gz.sha256). A new NSH changes these places together:
#   1. the URL and the checksum of each of the three stages nsh-amd64, nsh-arm64 and nsh-web;
#   2. ARG NSH_VERSION in the two stages web-app and licence-texts;
#   3. "nsh" in app/nsh.json and in app/testing/nsh.json;
#   4. the gate scripts: scripts/lint.sh, scripts/gate-in-linux.sh and .github/workflows/rust.yml
#      install and check the version that app/nsh.json names, but scripts/lint.sh names the
#      version in a comment and in a sentence, and README.md in its install command.
# Then run the gate, and check the page's content security policy in
# crates/observatory-server/src/http/site.rs, which says what NSH's packaged page needs. The stage
# web-app stops when this file and app/nsh.json name different versions.
FROM scratch AS nsh-amd64
ADD --checksum=sha256:cb087e1e6afeb4ce4c2e70d8f803ccffe376b0a73d48605e492ec50fbbd45bec \
    https://github.com/longbridge/nsh/releases/download/v0.7.2/nsh-linux-x86_64.tar.gz /nsh.tar.gz

FROM scratch AS nsh-arm64
ADD --checksum=sha256:8ac73c12fb0936707eb2216f66b63c2b359bcb9d4b553c2cca13e6add5af84b0 \
    https://github.com/longbridge/nsh/releases/download/v0.7.2/nsh-linux-arm64.tar.gz /nsh.tar.gz

FROM nsh-${BUILDARCH} AS nsh

# NSH's runtime for the browser, which `nsh package --target web` needs. NSH would download it
# itself the first time (`nsh component add web`), without a pinned checksum; here it is
# downloaded once, checked like the two above, and put where that command puts it. It is the
# same file for every processor.
FROM scratch AS nsh-web
ADD --checksum=sha256:d5b4de432bffa961bd5df8eda3853b791b4c9f07993c22a6a026a206aa455d5d \
    https://github.com/longbridge/nsh/releases/download/v0.7.2/nsh-web.tar.gz /nsh-web.tar.gz

# musl's licence. Rust's musl targets link musl 1.2.5 into both programs (Rust's own CI script,
# src/ci/docker/scripts/musl.sh, names that version), and the toolchain carries no text of its
# licence; its COPYRIGHT comes from musl's repository at that version, checked like the files above.
FROM scratch AS musl-licence
ADD --checksum=sha256:f9bc4423732350eb0b3f7ed7e91d530298476f8fec0c6c427a1c04ade22655af \
    https://git.musl-libc.org/cgit/musl/plain/COPYRIGHT?h=v1.2.5 /COPYRIGHT

# ---------------------------------------------------------------------------------------------
# web-app: the app packaged for the browser (`nsh package app --target web`), without the
# network. Its files are the same on every processor, so it is packaged once, on the build
# machine's own. The toolchain image is reused: it has tar, and NSH needs only the C library.
FROM toolchain AS web-app
ARG NSH_VERSION=0.7.2
COPY --from=nsh /nsh.tar.gz /tmp/nsh.tar.gz
COPY --from=nsh-web /nsh-web.tar.gz /tmp/nsh-web.tar.gz
# Both unpack into nsh/: the program, and the runtime/web/ and components/web.json of the component.
RUN tar -xzf /tmp/nsh.tar.gz -C /opt && tar -xzf /tmp/nsh-web.tar.gz -C /opt && rm /tmp/nsh*.tar.gz
COPY app ./app
RUN --network=none set -eu; \
    if ! grep -q "\"nsh\": *\"=$NSH_VERSION\"" app/nsh.json; then \
      echo "error: app/nsh.json names another NSH than $NSH_VERSION, which deploy/Dockerfile downloads; change the places that the comment above the stage nsh-amd64 lists to that release, then build again." >&2; \
      exit 1; \
    fi; \
    found=$(/opt/nsh/bin/nsh --version | cut -d ' ' -f 2); \
    if [ "$found" != "$NSH_VERSION" ]; then \
      echo "error: the download holds NSH $found, not $NSH_VERSION; check the URLs of the stages nsh-amd64 and nsh-arm64." >&2; \
      exit 1; \
    fi; \
    /opt/nsh/bin/nsh package app --target web --out /out; \
    test -f /out/Observatory/index.html

# ---------------------------------------------------------------------------------------------
# cargo-about: the tool that collects the licence texts of the crates. cargo-about 0.9.3 is
# under MIT OR Apache-2.0. It is built from crates.io with its own Cargo.lock (--locked), and it
# is a tool of the build only: no file of it reaches the image or the host tool.
FROM toolchain AS cargo-about
# The program itself is behind the crate's feature `cli`.
RUN cd / && cargo install --locked --features cli --root /opt/cargo-about cargo-about@0.9.3

# ---------------------------------------------------------------------------------------------
# crate-licences: the licence text of every crate compiled into the two programs, for both
# targets, without the network; and the list of those crates, which the next stage checks the
# texts against. The list comes from cargo itself, not from cargo-about, so that the check does
# not trust the tool it checks.
FROM sources AS crate-licences
COPY --from=cargo-about /opt/cargo-about/bin/cargo-about /usr/local/bin/cargo-about
COPY deploy/about.toml deploy/about.hbs ./deploy/
RUN --network=none set -eu; \
    mkdir -p /out; \
    # --fail: a crate whose licence cargo-about cannot tell stops the build.
    cargo about generate --frozen --fail --workspace --config deploy/about.toml --output-file /out/crates.txt deploy/about.hbs; \
    for package in observatory-server observatory-cli; do \
      for target in x86_64-unknown-linux-musl aarch64-unknown-linux-musl; do \
        cargo tree --frozen --edges normal --target "$target" --package "$package" --prefix none --format '{p}'; \
      done; \
    done | sort -u > /out/compiled-crates.txt

# ---------------------------------------------------------------------------------------------
# licence-texts: THIRD-PARTY-LICENCES.txt, put together and checked. python:3.13-slim-trixie is
# the Python project's own image on Debian 13; it runs the check, scripts/check_licence_texts.py,
# which fails when the file leaves out a crate that is compiled into a program, the fonts or NSH.
FROM --platform=$BUILDPLATFORM python:3.13-slim-trixie@sha256:168d3a5d10f2152f8e8d77b6843ac82c22a846cfefeef7afdf9aa630404e82a7 AS licence-texts
ARG VERSION
ARG NSH_VERSION=0.7.2
WORKDIR /work
COPY --from=crate-licences /out/crates.txt /out/compiled-crates.txt ./
COPY app/assets/fonts/OFL-DMSans.txt app/assets/fonts/OFL-DMMono.txt ./fonts/
# The release of NSH holds its licence as LICENSE-APACHE, and its runtime for the browser lists the
# JavaScript packages it holds in browser/LICENSES.txt, which the packaged app carries as
# browser.<digest>/LICENSES.txt.
COPY --from=web-app /opt/nsh/LICENSE-APACHE ./nsh/LICENSE-APACHE
COPY --from=web-app /out/Observatory/ ./site/
# Rust's standard library, compiled into both programs, lists its notices in one HTML page.
COPY --from=toolchain /usr/local/rustup/toolchains/*/share/doc/rust/COPYRIGHT-library.html ./rust/
COPY --from=musl-licence /COPYRIGHT ./musl/COPYRIGHT
COPY scripts/check_licence_texts.py deploy/html_to_text.py ./
RUN --network=none set -eu; \
    python3 -I html_to_text.py rust/COPYRIGHT-library.html > rust/COPYRIGHT-library.txt; \
    browser=$(find site -maxdepth 2 -type f -path 'site/browser.*/LICENSES.txt' | head -n 1); \
    test -n "$browser" || { echo "error: the packaged web app holds no browser.*/LICENSES.txt; look at what NSH $NSH_VERSION packages, and change this stage." >&2; exit 1; }; \
    { \
      echo "Third-party licences of Observatory $VERSION"; \
      echo ""; \
      echo "Observatory is under the Apache License 2.0 (the file LICENSE beside this one). This file"; \
      echo "holds the licences of the third-party parts that the build puts into its programs and its"; \
      echo "web app:"; \
      echo ""; \
      echo "- the Rust crates compiled into observatory-server and the host tool observatory;"; \
      echo "- Rust's standard library, compiled into both programs;"; \
      echo "- musl 1.2.5, the C library that both programs are linked with;"; \
      echo "- the two fonts of the web app;"; \
      echo "- NSH's own licence, and the JavaScript packages that NSH lists for its runtime in the browser."; \
      echo ""; \
      echo "It does not cover what NSH $NSH_VERSION does not publish: the Rust crates compiled into NSH's"; \
      echo "runtime for the browser (nsh.<digest>.wasm), and the origin and the licence of"; \
      echo "nsh-syntaxes.<digest>.bin and nsh-math.<digest>.bin, which the web app holds. NSH names neither."; \
      echo "Nor does it cover the files of the server image's base, gcr.io/distroless/static-debian13,"; \
      echo "whose notices the image carries in /usr/share/doc/."; \
      echo ""; \
      echo "The build writes this file (deploy/Dockerfile); do not edit it by hand."; \
      echo ""; \
      echo "== Rust crates =="; \
      echo ""; \
      cat crates.txt; \
      echo ""; \
      echo "== Rust standard library =="; \
      echo ""; \
      echo "Rust's standard library is under the MIT License or the Apache License 2.0; its notices,"; \
      echo "with those of the crates it holds, follow as Rust ships them (COPYRIGHT-library.html, as text)."; \
      echo ""; \
      cat rust/COPYRIGHT-library.txt; \
      echo ""; \
      echo "== musl =="; \
      echo ""; \
      echo "musl 1.2.5, the C library of the two programs, is under the MIT License: its COPYRIGHT follows."; \
      echo ""; \
      cat musl/COPYRIGHT; \
      echo ""; \
      echo "== Fonts =="; \
      echo ""; \
      echo "The web app bundles two fonts, each under the SIL Open Font License 1.1."; \
      echo ""; \
      echo "DM Sans 4.004 (app/assets/fonts/DMSans-Variable.ttf), from github.com/google/fonts, ofl/dmsans"; \
      echo ""; \
      cat fonts/OFL-DMSans.txt; \
      echo ""; \
      echo "DM Mono 1.000 (app/assets/fonts/DMMono-Regular.ttf), from github.com/google/fonts, ofl/dmmono"; \
      echo ""; \
      cat fonts/OFL-DMMono.txt; \
      echo ""; \
      echo "== NSH =="; \
      echo ""; \
      echo "NSH $NSH_VERSION (https://nsh.dev, source at github.com/longbridge/nsh) is under the Apache"; \
      echo "License 2.0. The web app holds its runtime: nsh.<digest>.wasm, nsh.<digest>.js and the"; \
      echo "files of browser.<digest>/."; \
      echo ""; \
      cat nsh/LICENSE-APACHE; \
      echo ""; \
      echo "NSH's runtime in the browser holds these packages, with their licences, as NSH lists"; \
      echo "them in browser.<digest>/LICENSES.txt:"; \
      echo ""; \
      cat "$browser"; \
    } > THIRD-PARTY-LICENCES.txt; \
    python3 -I check_licence_texts.py --texts THIRD-PARTY-LICENCES.txt --crates compiled-crates.txt \
      --whole fonts/OFL-DMSans.txt --whole fonts/OFL-DMMono.txt --whole nsh/LICENSE-APACHE \
      --whole musl/COPYRIGHT --whole "$browser" --whole rust/COPYRIGHT-library.txt

# ---------------------------------------------------------------------------------------------
# tools: the host tool for both processor types, with the licence texts beside it. deploy/build.sh
# writes this stage into target/deploy/ (--target tools --output type=local,dest=target/deploy).
FROM scratch AS tools
COPY --from=programs /out/amd64/observatory /observatory-linux-x86_64
COPY --from=programs /out/arm64/observatory /observatory-linux-arm64
COPY --from=licence-texts /work/THIRD-PARTY-LICENCES.txt /THIRD-PARTY-LICENCES.txt
COPY LICENSE /LICENSE
# The list of crates that the check above held the file to, for scripts/test-install.sh, which
# checks the file in the image against it without cargo.
COPY --from=crate-licences /out/compiled-crates.txt /compiled-crates.txt

# ---------------------------------------------------------------------------------------------
# server: the server image, the default target.
#
# gcr.io/distroless/static-debian13:nonroot holds no shell, no package manager and no C library:
# only certificates of authorities, time zones, /etc/passwd with the user nonroot (65532, the
# user the install runs the server as) and /tmp. The server is one static program and needs
# nothing else, so the image is about the size of its two parts. `scratch` would be a few
# hundred kilobytes smaller, but has no named user and no maintained base whose fixes the
# digest can follow. The server needs no shell at run time: its health probe is the program
# itself (observatory-server healthcheck).
FROM gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5 AS server
ARG TARGETARCH
ARG VERSION
COPY --from=programs --chmod=0755 /out/${TARGETARCH}/observatory-server /usr/local/bin/observatory-server
COPY --from=web-app /out/Observatory/ /usr/share/observatory/web-app/
COPY --from=licence-texts /work/THIRD-PARTY-LICENCES.txt /usr/share/observatory/THIRD-PARTY-LICENCES.txt
COPY LICENSE /usr/share/observatory/LICENSE
LABEL org.opencontainers.image.title="observatory-server" \
      org.opencontainers.image.description="The Observatory server and its web app." \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.licenses="Apache-2.0" \
      org.opencontainers.image.source="https://github.com/qdhenry/observatory"
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/observatory-server"]
