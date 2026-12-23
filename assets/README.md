# Demo recordings

Run these commands from the repository root with VHS, ttyd, FFmpeg, and FiraCode Nerd Font Mono installed.

```bash
cargo build --release --locked
mkdir -p target/recordings
vhs assets/demo.tape
vhs assets/mcp.tape
assets/export-demos.sh
```

Both tapes run the real binary at normal speed in a temporary project created by `demo-setup.sh`, so personal tasks are never read or changed. In the MCP clip a background script sends real `tools/call` requests to `quicktodo mcp` while the TUI is open. No AI agent is involved in the recording.

The frame and colors match the Tomatui recordings. Check the first and last frames after recording again, because capture timing can vary.
