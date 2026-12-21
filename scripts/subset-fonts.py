#!/usr/bin/env python3
"""Rebuild embedded regional faces using the same inventory as the UI tests."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unicodedata
import urllib.request

BASE = "https://raw.githubusercontent.com/notofonts/noto-cjk/Sans2.004/Sans/OTF"
SOURCES = {
    "zh-TW": ("TraditionalChinese", "tc", "dce08bd4fd91aa8aa76ed8fea4b694c2dfb8550f67871e326843212ddbeb88b4"),
    "zh-CN": ("SimplifiedChinese", "sc", "2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b"),
    "ja": ("Japanese", "jp", "68a3fc98800b2a27b371f2fb79991daf3633bd89309d4ffaa6946fd587f375b5"),
    "ko": ("Korean", "kr", "6bcb2a0703aa137e874fc2dffa85f6c21ba9a67fa329e81b8c801663af7e992a"),
}
FONTS = Path("fonts")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def source(directory, code):
    region, suffix, expected = SOURCES[code]
    path = directory / f"NotoSansCJK{suffix}-Regular.otf"
    if not path.is_file():
        with urllib.request.urlopen(f"{BASE}/{region}/{path.name}", timeout=120) as response:
            data = response.read()
        if digest(data) != expected:
            raise ValueError(f"{code} download checksum mismatch")
        path.write_bytes(data)
    if digest(path.read_bytes()) != expected:
        raise ValueError(f"{code} source checksum mismatch")
    return path


def outlines(font):
    from fontTools.pens.recordingPen import RecordingPen

    glyphs = font.getGlyphSet()
    for char in "骨返":
        pen = RecordingPen()
        glyphs[font.getBestCmap()[ord(char)]].draw(pen)
        yield pen.value


def build(path, code, chars, destination):
    from fontTools import subset
    from fontTools.ttLib import TTFont

    font = TTFont(path, recalcTimestamp=False)
    reference = list(outlines(font))
    options = subset.Options()
    options.layout_features = []
    options.hinting = False
    options.recalc_timestamp = False
    options.name_IDs = [0, 2, 5, 13, 14]
    cutter = subset.Subsetter(options=options)
    cutter.populate(text="".join(sorted(chars)))
    cutter.subset(font)
    family = f"acalc UI {code}"
    ps = f"acalcUI-{code}-Regular"
    for key, name in [(1, family), (3, ps), (4, family + " Regular"), (6, ps)]:
        font["name"].setName(name, key, 3, 1, 0x409)
    cff = font["CFF "].cff
    cff.fontNames[0] = ps
    top = cff.topDictIndex[0]
    top.FamilyName, top.FullName = family, family + " Regular"
    for i, fd in enumerate(top.FDArray):
        fd.FontName = f"{ps}-{i}"
    font.save(destination)
    result = TTFont(destination)
    if list(outlines(result)) != reference:
        raise ValueError(f"{code} regional outlines changed")
    missing = chars - set(map(chr, result.getBestCmap()))
    if missing:
        raise ValueError(f"{code} missing {sorted(missing)}")
    return reference


def export_inventory(inventory):
    with tempfile.TemporaryDirectory() as tmp:
        # Compile only the catalog tests against the library. The desktop
        # binary embeds the files this command must be able to recreate.
        compiled = subprocess.run(["cargo", "build", "--locked", "--lib", "--message-format=json"],
                                  check=True, stdout=subprocess.PIPE, text=True)
        artifacts = [Path(path) for line in compiled.stdout.splitlines()
                     for path in json.loads(line).get("filenames", [])]
        library = next(path for path in artifacts if path.name == "libacalc.rlib")
        search = [f"-Ldependency={d}" for d in sorted({p.parent for p in artifacts})]
        runner = Path(tmp) / ("inventory.exe" if os.name == "nt" else "inventory-test")
        subprocess.run(["rustc", "--edition=2021", "--test", "src/i18n/mod.rs",
                        "--extern", f"acalc={library}", *search,
                        "-o", runner], check=True)
        subprocess.run([runner, "export_font_inventory"], check=True,
                       env=dict(os.environ, ACALC_GLYPHS=str(inventory)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sources", type=Path, nargs="?", help="cache outside the repository")
    parser.add_argument("--inventory", type=Path, help="only export the catalog to this TSV file")
    parser.add_argument("--check", action="store_true", help="compare without writing subsets")
    args = parser.parse_args()
    if args.inventory:
        if args.sources or args.check:
            parser.error("--inventory takes no other options")
        export_inventory(args.inventory)
        return
    if not args.sources:
        parser.error("expected a source cache directory")
    import fontTools
    from fontTools.ttLib import TTFont

    if fontTools.version != "4.59.1":
        parser.error("install fonttools==4.59.1")
    args.sources.mkdir(parents=True, exist_ok=True)
    base = set()
    for face in ["Ubuntu-Regular.ttf", "JetBrainsMonoNL-Regular.ttf"]:
        base.update(map(chr, TTFont(FONTS / face).getBestCmap()))
    with tempfile.TemporaryDirectory() as tmp:
        inventory = Path(tmp) / "inventory"
        export_inventory(inventory)
        needed = {code: set("骨返") for code in SOURCES}
        for line in inventory.read_text(encoding="utf-8").splitlines():
            code, key, text = line.split("\t", 2)
            if not unicodedata.is_normalized("NFC", text):
                raise ValueError(f"{code} {key} requires NFC")
            if code in needed:
                needed[code].update(set(text) - base)
        fingerprints = set()
        for code, chars in needed.items():
            name = f"acalc-{code}.otf"
            out = Path(tmp) / name
            reference = build(source(args.sources, code), code, chars, out)
            fingerprints.add(repr(reference))
            data = out.read_bytes()
            print(code, len(chars), len(data), digest(data))
            if args.check:
                if (FONTS / name).read_bytes() != data:
                    raise ValueError(f"stale {name}")
            else:
                (FONTS / name).write_bytes(data)
        if len(fingerprints) != len(SOURCES):
            raise ValueError("expected distinct regional outlines for 骨 and 返")


if __name__ == "__main__":
    main()
