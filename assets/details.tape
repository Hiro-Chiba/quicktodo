# The full-text view and the list of every control.
Output target/recordings/details.mp4
Set Shell "bash"
Set FontSize 32
Set FontFamily "FiraCode Nerd Font Mono"
Set Width 1600
Set Padding 44
Set Margin 48
Set MarginFill "#070B12"
Set BorderRadius 20
Set WindowBar Colorful
Set Framerate 30
Set CursorBlink false
Set Theme "Catppuccin Mocha"
Set Height 1300
Set TypingSpeed 45ms
Env NO_COLOR ""
Env COLORTERM "truecolor"

Hide
Type@1ms `source assets/demo-setup.sh; quicktodo add "Write release notes that explain the new storage rules, the minimum Rust version, and how to move an existing list to another machine without losing its order" >/dev/null; clear`
Enter
Sleep 1s
Show
Sleep 400ms
Type "quicktodo"
Sleep 300ms
Enter
Sleep 1200ms
Type "jjj"
Sleep 600ms
Type "v"
Sleep 2200ms
Type "v"
Sleep 600ms
Type "?"
Sleep 1500ms
Sleep 1500ms
Type "?"
Sleep 800ms
Hide
Type "q"
Sleep 300ms
