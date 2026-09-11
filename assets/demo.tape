# Run from the repository root with `cargo build --release --locked` and
# `vhs assets/demo.tape`. Requires VHS, ttyd, and FFmpeg.
Output assets/demo.gif

Set Shell "bash"
Set FontSize 20
Set Width 900
Set Height 420
Set Padding 20
Set Framerate 10
Set TypingSpeed 60ms
Set Theme "Catppuccin Mocha"

Hide
Type `export PATH="$PWD/target/release:$PATH"; DEMO_DIR=$(mktemp -d); cd "$DEMO_DIR"; trap 'rm -rf "$DEMO_DIR"' EXIT; quicktodo init; quicktodo add "Plan the next release"; quicktodo add "Polish the README"; quicktodo add "Ship something small"; export PS1='$ '; clear`
Enter
Sleep 500ms
Show
Type "quicktodo"
Enter
Sleep 2s
Type "a"
Sleep 500ms
Type "Record a quick demo"
Sleep 500ms
Enter
Sleep 1s
Type "!"
Sleep 1s
Enter
Sleep 1500ms
Tab
Sleep 2s
Tab
Sleep 1s
Type "d"
Sleep 1500ms
Type "u"
Sleep 2s
Hide
Type "q"
Sleep 300ms
Type "exit"
Enter
