# Sourced by the tapes. Everything happens in a temporary project, so the
# recording never reads or changes personal tasks.
export PATH="$PWD/target/release:$PATH"
DEMO_DIR=$(mktemp -d)
cd "$DEMO_DIR" || exit 1
trap 'rm -rf "$DEMO_DIR"' EXIT
quicktodo init
quicktodo add "Plan the next release"
quicktodo add "Polish the README"
quicktodo add "Ship something small"

# Sends real tools/call requests, one at a time, while the TUI is open.
mcp_adds_tasks() {
  (
    sleep 5
    for text in "Fix the flaky login test" "Update the changelog" "Reply to the review"; do
      printf '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"quicktodo_add","arguments":{"text":"%s"}}}\n' "$text"
      sleep 1.2
    done
  ) | quicktodo mcp >/dev/null 2>&1 &
  disown
}
PS1='$ '
clear
