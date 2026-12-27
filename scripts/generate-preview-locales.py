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


EXTRA_KEYS = (
    "theme_light_label",
    "theme_dark_label",
    "appearance_heading",
    "settings_output_heading",
    "chk_append_format_suffix",
    "tooltip_append_format_suffix",
    "label_max_size",
    "label_max_width",
    "label_max_height",
    "preset_custom",
    "log_unused_css_rules_removed",
    "tooltip_zoom",
    "section_standard_optimizations",
    "section_experimental_features",
    "label_quality_short",
    "label_reader_preset",
    "tooltip_reader_preset",
    "chk_remove_unused_css",
    "tooltip_remove_unused_css",
    "chk_strip_alt",
    "tooltip_strip_alt",
    "btn_cancel",
    "log_cancelled",
    "tooltip_cancel",
    "label_cancelling",
    "label_unsaved_changes",
    "btn_confirm_reset",
    "label_zoom_in",
    "label_zoom_out",
    "label_zoom_reset",
    "label_confirm_clear",
    "label_preset_locked",
    "label_collisions_convert_note",
)
LANG_CONST_RE = re.compile(r'lang_const!\(([a-z_]+),\s*\{(.*?)\}\);', re.S)
LANG_ARM_RE = re.compile(r'([A-Za-z]+(?:\s*\|\s*[A-Za-z]+)*)\s*=>\s*"((?:[^"\\]|\\.)*)"')


def extract() -> dict:
    locales = {}
    for path in sorted(I18N_DIR.glob("*.rs")):
        if path.stem in ("mod", "extra"):
            continue
        fields = {name: unescape(value) for name, value in FIELD_RE.findall(path.read_text(encoding="utf-8"))}
        if fields:
            locales[path.stem] = fields
    return locales


def extract_extra(expected_codes: list[str]) -> dict:
    extra_path = I18N_DIR / "extra.rs"
    text = extra_path.read_text(encoding="utf-8")
    wanted = set(EXTRA_KEYS)
    by_code = {code: {} for code in expected_codes}
    expected_set = set(expected_codes)
    found_keys = set()
    for name, body in LANG_CONST_RE.findall(text):
        if name not in wanted:
            continue
        found_keys.add(name)
        for lhs, raw_val in LANG_ARM_RE.findall(body):
            val = unescape(raw_val)
            for variant in lhs.split("|"):
                code = variant.strip().lower()
                if code in expected_set:
                    by_code[code][name] = val
    missing_keys = sorted(wanted - found_keys)
    if missing_keys:
        raise SystemExit(f"extra.rs missing expected lang_const! keys: {missing_keys}")
    for code in expected_codes:
        missing = sorted(wanted - set(by_code[code]))
        if missing:
            raise SystemExit(f"extra.rs locale {code} missing keys: {missing}")
    return by_code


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
    extra = extract_extra(codes)
    payload = {
        "_generated": "scripts/generate-preview-locales.py from src/i18n/*.rs — do not edit",
        "languages": codes,
        "locales": {code: locales[code] for code in codes},
        "extra": {code: extra[code] for code in codes},
    }
    return json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=False) + "\n"


def main() -> int:
    locales = extract()
    rendered = render(locales)
    if "--check" in sys.argv[1:]:
        current = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if current != rendered:
            print(
                "locales.generated.json is stale; run "
                "python3 scripts/generate-preview-locales.py",
                file=sys.stderr,
            )
            return 1
        print(f"locales.generated.json up to date ({len(locales)} languages)")
        return 0
    OUT.write_text(rendered, encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)} ({len(locales)} languages)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
