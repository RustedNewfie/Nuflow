#!/usr/bin/env python3
"""Generate the preview locale snapshot from the Rust i18n sources (NF-08).

The Rust `src/i18n/<code>.rs` files are the single source of truth for UI
strings. This script extracts every `Translations` field into
`.preview/src/lib/locales.generated.json` (44 languages) so the web preview
never hand-maintains a divergent copy.

Usage:
    python3 scripts/generate-preview-locales.py           # regenerate
    python3 scripts/generate-preview-locales.py --check   # CI drift check
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
I18N_DIR = ROOT / "src" / "i18n"
OUT = ROOT / ".preview" / "src" / "lib" / "locales.generated.json"

FIELD_RE = re.compile(r'^\s{4}([a-z_]+):\s*"((?:[^"\\]|\\.)*)",?\s*$', re.M)


def unescape(raw: str) -> str:
    # Decode Rust string escapes.
    if "\\" not in raw:
        return raw
    out = []
    i = 0
    while i < len(raw):
        ch = raw[i]
        if ch != "\\":
            out.append(ch)
            i += 1
            continue
        nxt = raw[i + 1]
        if nxt == "u" and raw[i + 2] == "{":
            end = raw.index("}", i)
            out.append(chr(int(raw[i + 3 : end].replace("_", ""), 16)))
            i = end + 1
        else:
            out.append({"n": "\n", "t": "\t", "r": "\r", "0": "\0"}.get(nxt, nxt))
            i += 2
    return "".join(out)


def extract() -> dict:
    locales = {}
    for path in sorted(I18N_DIR.glob("*.rs")):
        if path.stem in ("mod", "extra"):
            continue
        fields = {name: unescape(value) for name, value in FIELD_RE.findall(path.read_text(encoding="utf-8"))}
        if fields:
            locales[path.stem] = fields
    return locales


def render(locales: dict) -> str:
    codes = sorted(locales)
    reference = set(locales["en"]) if "en" in locales else set()
    for code in codes:
        keys = set(locales[code])
        if keys != reference:
            raise SystemExit(
                f"locale {code} keys differ from en: "
                f"missing={sorted(reference - keys)} extra={sorted(keys - reference)}"
            )
    payload = {
        "_generated": "scripts/generate-preview-locales.py from src/i18n/*.rs — do not edit",
        "languages": codes,
        "locales": {code: locales[code] for code in codes},
    }
    return json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=False) + "\n"


def main() -> int:
    rendered = render(extract())
    if "--check" in sys.argv[1:]:
        current = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if current != rendered:
            print(
                "locales.generated.json is stale; run "
                "python3 scripts/generate-preview-locales.py",
                file=sys.stderr,
            )
            return 1
        print(f"locales.generated.json up to date ({len(extract())} languages)")
        return 0
    OUT.write_text(rendered, encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)} ({len(extract())} languages)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
