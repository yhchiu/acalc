"""Check each unpacked release executable or thin Universal 2 slice offline."""
from pathlib import Path
import sys

fonts = Path(__file__).resolve().parents[2] / "fonts"
subsets = [fonts / f"acalc-{code}.otf" for code in ("zh-TW", "zh-CN", "ja", "ko")]
licenses = [fonts / f"{face}-LICENSE.txt" for face in (
    "Ubuntu", "JetBrainsMono", "NotoSansCJK", "NotoEmoji", "emoji-icon"
)]
base = [fonts / "Ubuntu-Regular.ttf", fonts / "JetBrainsMonoNL-Regular.ttf"]

if not sys.argv[1:]:
    raise SystemExit("expected at least one unpacked executable")
for name in sys.argv[1:]:
    data = Path(name).read_bytes()
    # CFF OpenType headers start with OTTO and a big-endian table count.
    # Also catch an extra regional font, even if the four subsets are intact.
    if data.count(b"OTTO\x00") != len(subsets):
        raise SystemExit(f"{name}: unexpected number of CFF OpenType fonts")
    for asset in [*subsets, *licenses, *base]:
        blob = asset.read_bytes()
        if asset in subsets and len(blob) > 256 * 1024:
            raise SystemExit(f"{asset.name}: check for a full regional font")
        if data.count(blob) != 1:
            raise SystemExit(f"{name}: expected one copy of {asset.name}")
    print(f"{name}: four regional subsets, base faces and licenses verified")
