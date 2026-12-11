#!/usr/bin/env just --justfile
# 'justfile'
# just-repo: https://github.com/casey/just
# just-docs: https://just.systems/man/en/

@_default:
    just --list --unsorted

# run ry.dev python repl
repl:
    uv run python -m ry.dev

# dev run build + tests
dev: develop test

# uv sync
sync:
    uv sync --inexact

# maturin develop
develop:
    uv run maturin develop --profile fast-build --features "mimalloc"

# maturin develop (shorthand)
mat *ARGS:
    uv run maturin develop --uv {{ ARGS }}

# cargo test
cargo-test:
    cargo test

# build
build: cargo-test
    uv run maturin build

# build release
build-release:
    uv run maturin build --release --features "mimalloc"

# build wheel w/ zig (glibc 2.17 / manylinux2014)
build-zig *ARGS:
    uv run maturin build --zig --compatibility manylinux2014 --profile release-thin --features "mimalloc" {{ ARGS }}

# needs: rustup target add x86_64-unknown-linux-musl

# build musl wheel w/ zig (no vendored libgcc_s) ~ cp314 to match check-zig-musl
build-zig-musl *ARGS:
    uv run maturin build --zig --target x86_64-unknown-linux-musl --compatibility musllinux_1_2 --profile release-thin -i "$(uv python find 3.14)" {{ ARGS }}

# import-check the zig glibc wheel(s) in target/wheels on a glibc 2.17 box
check-zig:
    docker run --rm -v "$PWD/target/wheels:/wheels:ro" quay.io/pypa/manylinux2014_$(uname -m) sh -c 'set -e; ldd --version | head -1; for py in /opt/python/cp31[1-5]*/bin/python; do $py -m pip install -q --no-index --find-links /wheels ry && $py -m ry > /dev/null && echo "ok $py"; done'

# import-check the musl wheel(s) in target/wheels on alpine
check-zig-musl:
    docker run --rm -v "$PWD/target/wheels:/wheels:ro" python:3.14-alpine sh -c 'pip install -q --no-index --find-links /wheels ry && python -m ry'

# maturin develop release
devrel:
    uv run maturin develop --release --features "mimalloc" --uv

# run pytest
doctest:
    uv run pytest --benchmark-skip --doctest-modules --doctest-glob="*.pyi" python

# run pytest
pytest +ARGS='python tests':
    uv run pytest --benchmark-skip --doctest-modules --doctest-glob="*.pyi" {{ ARGS }}

# run pytest (printing captured output)
pytestv:
    uv run pytest --benchmark-skip -rP

# run all test
test: pytest

# test ry package
test-release: build-release
    uv run pytest

# benchmark ry python package
bench *ARGS: build-release
    uv run pytest bench --benchmark-only --benchmark-warmup=on {{ ARGS }}

# ci rust checks
ci:
    cargo fmt -- --check
    cargo clippy --all-targets --features mimalloc -- -D warnings
    cargo test

# ci with python version target
ci-python-target PYTHON TARGET:
    PYO3_PYTHON="$(uv python find {{ PYTHON }})" \
    CARGO_TARGET_DIR="target/{{ TARGET }}" \
    just ci

# ci with pypy target
ci-pypy:
    just ci-python-target pypy@3.11 ci-pypy

# ci with cpython target
ci-cpython VERSION:
    just ci-python-target cpython@{{ VERSION }} ci-cpython

# ===========================================================================
# FMT ~ FMT ~ FMT ~ FMT ~ FMT ~ FMT ~ FMT ~ FMT ~ FMT ~ FMT ~ FMT ~ FMT ~ FMT
# ===========================================================================

# cargo format
cargo-fmt:
    cargo +nightly fmt --all -- --unstable-features --config group_imports=StdExternalCrate,imports_granularity=Module,reorder_imports=true
    cargo fmt --all

# cargo format check
cargo-fmtc:
    cargo fmt --all -- --check

# ruff check sorting of '__all__'
sort-all-check:
    uv run ruff check . --select RUF022 --preview --output-format=full

# ruff sort '__all__'
sort-all:
    uv run ruff check . --select RUF022 --preview --output-format=full --fix

# ruff format
ruff-fmt:
    uv run ruff format .
    uv run ruff check --select "I" --show-fixes --fix .

# ruff format check
ruff-fmtc:
    uv run ruff format . --check

# python format
fmtpy: sort-all ruff-fmt

# python format check
fmtcpy: sort-all-check ruff-fmtc

# justfile format
justfilefmt:
    just --fmt --unstable

# justfile format check
justfilefmtc:
    just --check --fmt --unstable

# format markdown
mdfmt:
    pnpm dlx prettier@latest --cache --prose-wrap=always -w CHANGELOG.md

# pyproject-fmt
pyprojectfmt:
    uvx pyproject-fmt . --keep-full-version

# format
fmt: cargo-fmt fmtpy justfilefmt mdfmt

# format check
fmtc: cargo-fmtc fmtcpy justfilefmtc

# ==========================================================================
# LINT ~ LINT ~ LINT ~ LINT ~ LINT ~ LINT ~ LINT ~ LINT ~ LINT ~ LINT ~ LINT
# ==========================================================================

# run ruff linter
ruff:
    uv run ruff check .

# run ruff + fix
ruffix:
    uv run ruff check . --fix --show-fixes

# run clippy
clippy:
    cargo clippy --all-targets --features mimalloc -- -W warnings

# run clippy with feature-powerset via cargo-hack
clippy-features:
    cargo hack --feature-powerset clippy --package ryo3-bytes
    cargo hack --feature-powerset clippy --package ryo3-lz4rip
    cargo hack --feature-powerset clippy --package ryo3-fspath
    cargo hack --feature-powerset clippy --package ryo3-http
    cargo hack --feature-powerset clippy --package ryo3-jiff
    cargo hack --feature-powerset clippy --package ryo3-std
    cargo hack --feature-powerset clippy --package ryo3-tokio
    cargo hack --feature-powerset clippy --exclude-no-default-features --package ryo3-tokio-websockets
    cargo hack --feature-powerset clippy --package ryo3-twox-hash
    cargo hack --feature-powerset clippy --package ryo3-ulid
    cargo hack --feature-powerset clippy --package ryo3-url
    cargo hack --feature-powerset clippy --package ryo3-uuid
    cargo hack --feature-powerset clippy --package ryo3-which
    cargo hack --feature-powerset clippy --package ryo3-serde
    cargo hack --feature-powerset clippy --exclude-no-default-features -F ring --package ryo3-reqwest

# run cargo check with feature-powerset via cargo-hack
check-features:
    cargo hack --feature-powerset check --package ryo3-bytes
    cargo hack --feature-powerset check --package ryo3-lz4rip
    cargo hack --feature-powerset check --package ryo3-fspath
    cargo hack --feature-powerset check --package ryo3-http
    cargo hack --feature-powerset check --package ryo3-jiff
    cargo hack --feature-powerset check --package ryo3-std
    cargo hack --feature-powerset check --package ryo3-tokio
    cargo hack --feature-powerset check --package ryo3-tokio-websockets
    cargo hack --feature-powerset check --package ryo3-twox-hash
    cargo hack --feature-powerset check --package ryo3-ulid
    cargo hack --feature-powerset check --package ryo3-url
    cargo hack --feature-powerset check --package ryo3-uuid
    cargo hack --feature-powerset check --package ryo3-which
    cargo hack --feature-powerset check --package ryo3-serde
    cargo hack --feature-powerset check --exclude-no-default-features -F ring --package ryo3-reqwest

# lint python and rust
lint: ruff clippy

# =====================================================================
# TYPECHECK ~ TYPECHECK ~ TYPECHECK ~ TYPECHECK ~ TYPECHECK ~ TYPECHECK
# =====================================================================

# run mypy type checker
mypy:
    uv run mypy --version
    uv run mypy --no-native-parser python/ry tests/ examples/ scripts/ bench/

# run ty typechecker
ty *ARGS:
    uv run ty check {{ ARGS }}

# typecheck python
typecheck: mypy ty

# run pyright
pyright:
    pyright

# =====================================================================
# PYTHON ~ PYTHON ~ PYTHON ~ PYTHON ~ PYTHON ~ PYTHON ~ PYTHON ~ PYTHON
# =====================================================================

# pip compile requirements
pip-compile:
    uv pip compile requirements.dev.in -n > requirements.dev.txt

_gen_init:
    uv run python scripts/gen.py > python/ry/__init__.py

_gen-py: _gen_init fmtpy

# generate code tasks
gen: _gen-py

# =====================================================================
# docs
# =====================================================================

# generate cargo docs for all crates (in workspace)
cargo-doc:
    cargo doc --no-deps --workspace

# generate depgraph for docs
depgraph-svg:
    uv run python scripts/dep-graph-mmd.py | mmdc -i - -o docs/src/assets/dep-graph.svg -t dark -b transparent

# =====================================================================
# CLEAN ~ CLEAN ~ CLEAN ~ CLEAN ~ CLEAN ~ CLEAN ~ CLEAN ~ CLEAN ~ CLEAN
# =====================================================================

# clean out local caches/artifacts/stuff
clean:
    cargo clean
    rm -rfv .mypy_cache .venv .pytest_cache
    find . -name "__pycache__" | xargs -n1 -t rm -frv
    find . -name '*.py[co]' | xargs -n1 -t rm -fv
    find . -name '*~' | xargs -n1 -t rm -fv
    find . -name '.*~' | xargs -n1 -t rm -fv

# show gh release notes (default: unreleased main)
release-notes tag="unreleased" prev="":
    gh api repos/{owner}/{repo}/releases/generate-notes -f tag_name={{ tag }} {{ if prev != "" { "-f previous_tag_name=" + prev } else { "" } }} --jq .body
