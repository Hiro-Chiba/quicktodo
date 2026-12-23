# The same list from the shell.
Output target/recordings/cli.mp4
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
Set Height 800
Set TypingSpeed 45ms
Env NO_COLOR ""
Env COLORTERM "truecolor"

Hide
Type@1ms `source assets/demo-setup.sh`
Enter
Sleep 1s
Show
Sleep 400ms
Type `quicktodo add "Write docs"`
Enter
Sleep 700ms
Type "quicktodo done 1"
Enter
Sleep 700ms
Type "quicktodo delete 2"
Enter
Sleep 700ms
Type "quicktodo list"
Enter
Sleep 2500ms
