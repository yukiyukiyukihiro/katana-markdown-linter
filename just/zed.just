# ============================================================
# Zed Extension
# ============================================================

zed-extension-compile:
    cd editors/zed && CARGO_TARGET_DIR="{{invocation_directory()}}/target/zed-check" cargo test --locked --lib
    cd editors/zed && CARGO_TARGET_DIR="{{invocation_directory()}}/target/zed-check" cargo check --target wasm32-wasip2 --locked

zed-extension-verify:
    python3 scripts/release/verify-zed-extension.py editors/zed "{{VERSION}}"

zed-extension-check: zed-extension-compile zed-extension-verify
