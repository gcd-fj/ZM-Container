#!/usr/bin/env python3
"""Rebuild the AVM2 regression SWF using the same ASC inputs as build-bridges.sh."""
import os
import argparse
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

root = Path(__file__).resolve().parent.parent
fixture = root / "crates/zm-player/tests/fixtures"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("name", nargs="?", default="JsonNumbers", choices=["ActivityDates", "JsonNumbers", "ArraySortOn", "ByteArrayRoundTrip", "SlowCallbackTrace", "MonsterBirthLookup", "HiddenTextLog", "ChestStateProbe"])
name = parser.parse_args().name
if name in ("MonsterBirthLookup", "HiddenTextLog"):
    fixture = root / "crates/zm-assets/tests/fixtures"
extra_abcs = []
with tempfile.TemporaryDirectory() as directory:
    source = Path(directory) / (name + ".as")
    shutil.copyfile(fixture / source.name, source)
    imports = []
    if name == "ChestStateProbe":
        base = Path(directory) / "zm5.as"
        shutil.copyfile(root / "assets/bridge/stubs/zm5.as", base)
        subprocess.run(["java", "-jar", os.environ["RUFFLE_ASC_JAR"], "-AS3", "-import", os.environ["RUFFLE_PLAYERGLOBAL"], str(base)], check=True)
        extra_abcs = [base.with_suffix(".abc").read_bytes(), (root / "assets/bridge/ZmLinuxZm5Bridge.abc").read_bytes()]
        imports = ["-import", str(base.with_suffix(".abc")), "-import", str(root / "assets/bridge/ZmLinuxZm5Bridge.abc")]
    subprocess.run([
        "java", "-jar", os.environ["RUFFLE_ASC_JAR"], "-AS3", "-import",
        os.environ["RUFFLE_PLAYERGLOBAL"], *imports, str(source),
    ], check=True)
    abc = source.with_suffix(".abc").read_bytes()


def tag(code, data):
    return struct.pack("<HI", (code << 6) | 63, len(data)) + data


body = b"\x08\x00" + struct.pack("<HH", 30 * 256, 1)
body += tag(69, struct.pack("<I", 8))  # ActionScript 3
for i, extra in enumerate(extra_abcs):
    body += tag(82, b"\0" * 4 + ("probe-dependency-" + str(i)).encode() + b"\0" + extra)
body += tag(82, b"\0" * 4 + b"json-test\0" + abc)
body += tag(76, struct.pack("<HH", 1, 0) + name.encode("ascii") + b"\0")
body += tag(1, b"") + tag(0, b"")
# JSON is available from Flash Player 11 / SWF version 13 onward.
(fixture / (name + ".swf")).write_bytes(b"FWS\x14" + struct.pack("<I", 8 + len(body)) + body)
