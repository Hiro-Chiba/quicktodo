# The main README loop. See assets/README.md for how to record it.
Output target/recordings/demo.mp4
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
Set Height 760
Set TypingSpeed 45ms
Env NO_COLOR ""
Env COLORTERM "truecolor"

Hide
Type@1ms `source assets/demo-setup.sh`
Enter
Sleep 1s
Show
Sleep 400ms
Type "quicktodo"
Sleep 300ms
Enter
Sleep 1200ms
# Check off two tasks, then reopen one.
Enter
Sleep 1s
Type "j"
Sleep 500ms
Enter
Sleep 1s
Enter
Sleep 1s
# Add a task, mark it important, and move it up.
Type "a"
Sleep 400ms
Type "Record a demo"
Sleep 300ms
Enter
Sleep 900ms
Type "!"
Sleep 900ms
Type@400ms "KK"
Sleep 800ms
# Edit it.
Type "e"
Sleep 500ms
Type " video"
Sleep 400ms
Enter
Sleep 1s
# Hide completed tasks and show them again.
Tab
Sleep 1400ms
Tab
Sleep 900ms
# Delete and undo.
Type "d"
Sleep 1200ms
Type "u"
Sleep 1800ms
Hide
Type "q"
Sleep 300ms
