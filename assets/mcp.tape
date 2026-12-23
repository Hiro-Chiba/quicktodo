# Tasks sent to the MCP server appear in a list that is already open.
Output target/recordings/mcp.mp4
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
Env NO_COLOR ""
Env COLORTERM "truecolor"
Set Height 760
Set TypingSpeed 45ms

Hide
Type@1ms `source assets/demo-setup.sh; mcp_adds_tasks; clear`
Enter
Sleep 1s
Show
Sleep 400ms
Type "quicktodo"
Sleep 300ms
Enter
Sleep 7s
Hide
Type "q"
Sleep 300ms
