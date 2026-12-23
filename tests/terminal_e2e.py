#!/usr/bin/env python3
"""Drive the real TUI in a pseudo terminal and check what reaches the disk.

Unit tests cover state changes. This covers what they cannot: raw input,
terminal cleanup, and reloads caused by another process.
"""
import argparse
import fcntl
import os
import pty
import select
import signal
import struct
import subprocess
import tempfile
import termios
import time
from pathlib import Path

TIMEOUT = 10


class Session:
    def __init__(self, binary, project, home):
        self.output = b""
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            os.chdir(project)
            os.environ.update(HOME=str(home), TERM="xterm-256color")
            os.execv(binary, [binary])
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))

    def pump(self):
        if select.select([self.fd], [], [], 0.05)[0]:
            try:
                self.output += os.read(self.fd, 65536)
            except OSError:  # Linux reports the closed terminal as an error.
                pass

    def wait(self, description, condition):
        deadline = time.monotonic() + TIMEOUT
        while not condition():
            if time.monotonic() > deadline:
                raise AssertionError(f"timed out: {description}\n{self.output[-3000:]!r}")
            self.pump()

    def wait_screen(self, text):
        """Wait for text drawn since the last call, then forget older output."""
        self.wait(f"screen shows {text!r}", lambda: text.encode() in self.output)
        self.output = b""

    def send(self, keys):
        os.write(self.fd, keys.encode())

    def quit(self):
        self.output = b""
        self.send("q")
        status = []

        def exited():
            pid, code = os.waitpid(self.pid, os.WNOHANG)
            if pid:
                status.append(code)
            return bool(pid)

        self.wait("process exits", exited)
        self.pid = None
        for _ in range(3):
            self.pump()
        assert status == [0], f"unexpected exit status {status}"
        assert b"\x1b[?1049l" in self.output, "alternate screen was not left"
        assert b"\x1b[?2004l" in self.output, "bracketed paste was not disabled"

    def close(self):
        if self.pid:
            os.kill(self.pid, signal.SIGKILL)
            os.waitpid(self.pid, 0)
        os.close(self.fd)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--no-watch", action="store_true", help="skip the live reload check")
    args = parser.parse_args()
    binary = str(args.binary.resolve())

    with tempfile.TemporaryDirectory(prefix="quicktodo-e2e-") as root:
        project, home = Path(root, "project"), Path(root, "home")
        project.mkdir()
        home.mkdir()
        env = dict(os.environ, HOME=str(home))

        def cli(*arguments):
            subprocess.run([binary, *arguments], cwd=project, env=env, check=True,
                           stdout=subprocess.DEVNULL, timeout=TIMEOUT)

        cli("init")
        cli("add", "first")
        store = project / ".quicktodo/todos.md"

        def tasks():
            return [line for line in store.read_text().splitlines() if line.startswith("- ")]

        session = Session(binary, project, home)
        try:
            session.wait_screen("first")
            steps = [
                ("add with Japanese text", "a牛乳を買う\r", ["- [ ] first", "- [ ] 牛乳を買う"]),
                ("mark important", "!", ["- [ ] first", "- [ ] [!] 牛乳を買う"]),
                ("complete", "\r", ["- [ ] first", "- [x] [!] 牛乳を買う"]),
                ("reorder", "K", ["- [x] [!] 牛乳を買う", "- [ ] first"]),
                ("delete", "d", ["- [ ] first"]),
                ("undo", "u", ["- [x] [!] 牛乳を買う", "- [ ] first"]),
            ]
            for description, keys, expected in steps:
                session.send(keys)
                session.wait(description, lambda: tasks() == expected)
            if not args.no_watch:
                session.output = b""
                cli("add", "external")
                session.wait_screen("external")
            session.quit()
        finally:
            session.close()
        assert not list(home.iterdir()), "the global storage was touched"
    print("Terminal E2E passed")


if __name__ == "__main__":
    main()
