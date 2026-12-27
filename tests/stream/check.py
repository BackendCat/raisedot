"""Runs examples/stream the ways that a pipeline and a hasty user do: tests/stream/check.py PROGRAM

Whatever happens, it must not panic, and must end with the text that gives the terminal back, if anybody still reads.
"""
import fcntl
import os
import resource
import select
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import time

if not __debug__:
    raise SystemExit("This check needs Python assertions. Remove -O and unset PYTHONOPTIMIZE.")

LEAVE = b'\x1b[?2026l\x1b[0m\x1b[?25h\x1b[?1049l'
FRAME_END = b'\x1b[?2026l'
PIXEL = b'\xe9\xa9\x3c'
program = sys.argv[1]


def ran(arguments, frames):
    done = subprocess.run([program, *arguments.split()], input=frames, capture_output=True, timeout=10)
    return done.returncode, done.stdout.endswith(LEAVE), done.stderr


def started(*arguments):
    pipe = subprocess.PIPE
    return subprocess.Popen([program, *arguments], stdin=pipe, stdout=pipe, stderr=pipe, bufsize=0)


def read_until(child, end):
    deadline = time.monotonic() + 10
    text = b''
    while not text.endswith(end):
        left = deadline - time.monotonic()
        if left <= 0 or not select.select([child.stdout], [], [], left)[0]:
            raise TimeoutError(f'waiting for {end!r}')
        chunk = os.read(child.stdout.fileno(), 1 << 16)
        if not chunk:
            raise EOFError(f'stream closed before {end!r}')
        text = (text + chunk)[-len(end):]


def ends(child, seconds):
    try:
        return child.wait(seconds)
    except subprocess.TimeoutExpired:
        return None


with started('0', '1') as child:
    try:
        read_until(child, FRAME_END)
    except EOFError:
        pass
    else:
        raise AssertionError('expected EOF before a frame')

assert ran('1 1', b'') == ran('1 1', 2 * PIXEL) == (0, True, b'')

# A large size on the command line need not mean a large input.
def limit_memory():
    resource.setrlimit(resource.RLIMIT_AS, (1 << 30, 1 << 30))


for data, status in ((b'', 0), (PIXEL[:1], 1)):
    done = subprocess.run([program, '65535', '65535'], input=data, capture_output=True,
                          preexec_fn=limit_memory, timeout=10)
    assert done.returncode == status and done.stdout.endswith(LEAVE), done
    if data:
        assert b'within a frame of 65535 x 65535' in done.stderr, done

# The file has room for ENTER, but none for LEAVE.
def just_enter():
    signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
    size = len(b'\x1b[?1049h\x1b[?25l')
    resource.setrlimit(resource.RLIMIT_FSIZE, (size, size))


for data, message in ((b'', b'stream: '), (PIXEL[:1], b'within a frame of 1 x 1')):
    with tempfile.TemporaryFile() as output:
        done = subprocess.run([program, '1', '1'], input=data, stdout=output, stderr=subprocess.PIPE,
                              preexec_fn=just_enter, timeout=10)
        assert done.returncode == 1 and message in done.stderr, done

for cut in (PIXEL[:1], PIXEL + PIXEL[:2]):
    status, has_left, told = ran('1 1', cut)
    assert (status, has_left) == (1, True) and b'within a frame of 1 x 1' in told, told

folder = os.open('.', os.O_RDONLY)
done = subprocess.run([program, '1', '1'], stdin=folder, capture_output=True, timeout=10)
assert done.returncode == 1 and done.stdout.endswith(LEAVE) and done.stderr.startswith(b'stream: '), done

for arguments in ('', '1', '1 1 3', 'bad 1 1', b'\xff 1', b'1 \xff', '0 1', '1 65536'):
    status, _, told = ran(arguments, PIXEL)
    assert status == 2 and told.startswith(b'usage: '), (arguments, status, told)

child = started('1', '1')
child.stdout.close()
child.stdin.write(PIXEL)
assert child.wait(10) == 0 and child.stderr.read() == b'', 'a closed pipe'

for reason in (signal.SIGINT, signal.SIGTERM):
    child = started('1', '1')
    child.stdin.write(PIXEL)
    read_until(child, FRAME_END)
    child.send_signal(reason)
    read_until(child, LEAVE)
    assert child.wait(10) == 130 and child.stderr.read() == b'', reason

# Nobody reads, and the text of a frame is more than the pipe holds.
child = started('16', '9')
fcntl.fcntl(child.stdout, fcntl.F_SETPIPE_SZ, 4096)
child.stdin.write(os.urandom(3 * 16 * 9))
deadline = time.monotonic() + 10
while struct.unpack('i', fcntl.ioctl(child.stdout, termios.FIONREAD, bytes(4)))[0] < 2048:
    if child.poll() is not None or time.monotonic() >= deadline:
        raise AssertionError('stream did not fill the pipe')
    time.sleep(0.01)
child.send_signal(signal.SIGINT)
assert ends(child, 0.5) is None, 'the output was to be stuck'
child.send_signal(signal.SIGINT)
assert ends(child, 10) == 130, 'a second Ctrl+C'

print('stream ends well in every case')
