#!/usr/bin/env bash
# Stop hook: chặn kết thúc lượt nếu cargo test / clippy chưa pass.
# Exit 2 + stderr => Claude nhận lỗi và phải sửa tiếp.
input=$(cat)

# Tránh vòng lặp: nếu lượt này đã bị hook chặn 1 lần thì cho dừng.
if printf '%s' "$input" | grep -q '"stop_hook_active"[[:space:]]*:[[:space:]]*true'; then
  exit 0
fi

root="${CLAUDE_PROJECT_DIR:-$(pwd)}"
cd "$root" || exit 0

# Chưa có workspace thì bỏ qua.
[ -f Cargo.toml ] || exit 0

export PATH="$HOME/.cargo/bin:${USERPROFILE:+$(cygpath -u "$USERPROFILE" 2>/dev/null)/.cargo/bin:}$PATH"

if ! out=$(cargo test --workspace --quiet 2>&1); then
  printf 'cargo test --workspace FAILED:\n%s\n' "$(printf '%s' "$out" | tail -n 60)" >&2
  exit 2
fi

if ! out=$(cargo clippy --workspace --all-targets --quiet -- -D warnings 2>&1); then
  printf 'cargo clippy -D warnings FAILED:\n%s\n' "$(printf '%s' "$out" | tail -n 60)" >&2
  exit 2
fi

exit 0
