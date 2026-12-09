"""Run from any directory after cargo build --release. Uses the local Python reference."""
import argparse
from pathlib import Path
from statistics import median
import subprocess
import sys
import tempfile
from time import perf_counter

ROOT = Path(__file__).resolve().parents[1]
WORKLOADS = {
    "startup": "",
    "arithmetic": "0 20000 times 1 + repeat .",
    "recursive calls": ": down dup 0 > if 1 - down then ; 350 times 30 down drop repeat 1 .",
    "record updates": '{"name":"İpek"} 15000 times "status" "ready" put repeat "status" get .',
}
CASES = [
    ((ROOT / "examples/squares.fs").read_text(), "25\n"),
    (": first second ; : second dup * ; 9 first .", "81\n"),
    (": fact dup 2 < if drop 1 else dup 1 - fact * then ; 10 fact .", "3628800\n"),
    ("0 3 times 2 times 1 + repeat repeat begin 1 - dup 2 = until .", "2\n"),
    ("0 times 42 . repeat false if 1 else true if 2 else 3 then then .", "2\n"),
    ('{"title":"سلام İpek"} dup "title" "new" put "title" get . "title" get .', "new\nسلام İpek\n"),
]
for a in (-17, -1, 0, 1, 17):
    for b in (-3, -1, 1, 3):
        CASES.append((f"{a} {b} // . {a} {b} mod .", f"{a//b}\n{a%b}\n"))
ERRORS = [
    "1 +", ": bad\n 1 + ; bad", "1 0 mod", ": recurse recurse ; recurse",
    "begin false until", "-1 times repeat", "0 if missing then", '1 "x" +',
    '{"key":1,"key":2} .', "4097 times 0 repeat",
]


def invoke(command, path):
    return subprocess.run([*command, str(path)], cwd=ROOT, text=True,
                          capture_output=True, timeout=15)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("--benchmark", action="store_true")
    args = parser.parse_args()
    commands = ([sys.executable, "-m", "pyforth"], [str(args.binary.resolve())])
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "sample.fs"
        for source, expected in CASES:
            path.write_text(source, encoding="utf-8")
            for cmd in commands:
                result = invoke(cmd, path)
                assert (result.returncode, result.stdout) == (0, expected), (source, result)
        for source in ERRORS:
            path.write_text(source, encoding="utf-8")
            py, rust = [invoke(cmd, path) for cmd in commands]
            assert py.returncode == rust.returncode == 1 and py.stderr == rust.stderr, (source, py, rust)
        for source in ('9223372036854775807 1 +', '1.5 .', '[1] .', ': Ü 1 ;'):
            path.write_text(source, encoding="utf-8")
            result = invoke(commands[1], path)
            assert result.returncode == 1 and str(path) in result.stderr, result
        print(f"{len(CASES)} result comparisons, {len(ERRORS)} error comparisons, 4 native range/feature checks passed")
        if args.benchmark:
            for label, source in WORKLOADS.items():
                path.write_text(source, encoding="utf-8")
                times = [[], []]
                for trial in range(8):  # First pair warms the filesystem cache.
                    outputs = []
                    for i in ((0, 1) if trial % 2 == 0 else (1, 0)):
                        start = perf_counter()
                        result = invoke(commands[i], path)
                        if trial:
                            times[i].append((perf_counter() - start) * 1000)
                        result.check_returncode()
                        outputs.append(result.stdout)
                    assert outputs[0] == outputs[1]
                print(f"{label}: Python {median(times[0]):.2f} ms, Rust {median(times[1]):.2f} ms")


if __name__ == "__main__":
    main()
