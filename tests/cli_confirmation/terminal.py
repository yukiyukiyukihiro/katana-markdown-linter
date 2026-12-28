import os
import pty
import subprocess
import sys

_, binary, answer, path = sys.argv
master, slave = pty.openpty()
try:
    os.write(master, (answer + "\n").encode())
    result = subprocess.run([binary, "fix", "--unsafe", path], stdin=slave, timeout=10)
    sys.exit(result.returncode)
finally:
    os.close(master)
    os.close(slave)
