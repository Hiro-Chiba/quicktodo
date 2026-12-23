# User guide

[Back to README](../README.md) · [日本語](usage_ja.md)

## The list

| Key | Action |
| --- | --- |
| `j` / `k` or arrows | Select a task |
| `a` / `e` | Add or edit |
| `Enter` | Complete or reopen |
| `!` | Mark as important, or remove the mark |
| `J` / `K` | Move the task down or up |
| `Tab` | Switch between all and pending tasks |
| `d` | Delete |
| `u` | Undo the latest deletion |
| `v` | Read the full text |
| `?` | Show every control |
| `q` or `Ctrl+C` | Quit |

With a mouse, click to select, drag to reorder, and scroll to move through the list.

Every change is saved immediately, and the result appears at the bottom of the screen. Undo covers only the latest deletion. It is lost after another change or after the list is reloaded.

### Adding and editing

`Enter` saves and `Esc` cancels. Move the cursor with the left and right arrows, `Home`, and `End`. Long text scrolls with the cursor, and pasting works. A task is one line of up to 1,000 characters, and a list holds up to 10,000 tasks.

### Full text and help

Scroll with `j` / `k` or the arrows. `v` or `?` closes the view that it opened, and `Esc` and `q` close either one. `Home` and `End` jump to the start and end of the full text.

### When the file changes elsewhere

An open list reloads by itself when the CLI, an AI agent, or an editor changes the file. It waits until you finish typing. If you change a task before the reload, quicktodo asks which version to keep.

| Key | Action |
| --- | --- |
| `l` | Keep the tasks on screen and overwrite the file |
| `r` or `Esc` | Load the file and drop the change on screen |
| `q` | Quit without saving the change |

Builds made with `--no-default-features` do not watch the file. Restart quicktodo to see changes made elsewhere. The question above still appears before anything is overwritten.

## Shell commands

| Command | Action |
| --- | --- |
| `quicktodo add "Write docs"` | Add a task |
| `quicktodo list` | Show every task with its number |
| `quicktodo done 1` | Complete task 1 |
| `quicktodo delete 1` | Delete task 1 |
| `quicktodo clear` | Delete every task after a confirmation |
| `quicktodo clear --force` | Delete every task without asking |
| `quicktodo init` | Create a list for the current directory |
| `quicktodo path` | Show which file is in use |
| `quicktodo mcp` | Start the MCP server |

Task numbers are list positions, so run `list` again after deleting or reordering.

## MCP tools

The server offers these tools over stdio. Setup is in the [README](../README.md#share-it-with-an-ai-agent).

| Tool | Action |
| --- | --- |
| `quicktodo_list` | List all, pending, or completed tasks |
| `quicktodo_add` | Add a task |
| `quicktodo_edit` | Change the text of a task |
| `quicktodo_toggle` | Complete or reopen a task |
| `quicktodo_toggle_multiple` | Complete or reopen several tasks |
| `quicktodo_toggle_important` | Add or remove the important mark |
| `quicktodo_apply_priority_order` | Reorder pending tasks, keeping completed ones at the end |
| `quicktodo_delete` | Delete a task |
| `quicktodo_delete_multiple` | Delete several tasks |
| `quicktodo_clear` | Delete every task |
| `quicktodo_init` | Create a list for the server's directory and switch to it |

Tools that take several numbers change nothing if one number is invalid. Deleting through MCP does not ask for confirmation and cannot be undone with `u`, so consider requiring approval for `quicktodo_delete`, `quicktodo_delete_multiple`, and `quicktodo_clear` in your client.

## The task file

quicktodo uses `.quicktodo/todos.md` in the current directory when that directory has a `.quicktodo` folder, and `~/.quicktodo/todos.md` otherwise. Parent directories are not searched. On macOS and Linux, only your user can read the files it creates.

```markdown
- [ ] [!] An important task
- [x] A completed task
```

You can also write tasks with `*` or `+` bullets. They become `-` on the next save. Only checkbox lines are kept, so do not store other notes in this file.

quicktodo processes take turns writing. Other editors do not know about that lock, so avoid saving from both at the same moment.

### Errors when saving

- **`is a symbolic link`** means that a linked file or directory was found inside a project. Replace it with a regular one. To keep your global list elsewhere, link the `~/.quicktodo` directory instead.
- **`Not saved: the task file could not be read`** means that the file exists but could not be loaded, for example because it is not UTF-8 text. quicktodo leaves it untouched. Fix the file, then start quicktodo again.
- **`File too large`** means that the file is over 10 MB.
