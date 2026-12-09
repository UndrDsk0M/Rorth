"""Run tutorial snippets using the release binary passed on the command line."""
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

binary = Path(sys.argv[1]).resolve()
docs = Path(__file__).resolve().parents[1] / "native-docs"
with TemporaryDirectory() as directory:
    path = Path(directory) / "tutorial.fs"
    for page in sorted(docs.glob("*.md")):
        contents = page.read_text(encoding="utf-8")
        programs = re.findall(r"^```forth\n(.*?)^```$", contents, re.M | re.S)
        outputs = re.findall(r"^```text\n(.*?)^```$", contents, re.M | re.S)
        for source, expected in zip(programs, outputs, strict=True):
            path.write_text(source, encoding="utf-8")
            result = subprocess.run([binary, path], capture_output=True, text=True, check=True)
            assert result.stdout == expected, (page, result.stdout, expected)
            print(f"Passed {page.name}: {expected.strip()!r}")
