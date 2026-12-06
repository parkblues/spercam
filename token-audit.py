#!/usr/bin/env python3
"""Audit the appearance tokens defined in index.html.

Standalone: the app never imports or runs this file.
"""

import re
import sys
from pathlib import Path

REQUIRED_LIGHT = (
    "bg",
    "card",
    "label",
    "label-2",
    "label-3",
    "fill",
    "fill-strong",
    "sep",
    "accent-fill",
    "accent-fill-active",
    "accent-text",
    "accent-tint",
    "red-text",
    "menu-bg",
    "menu-shadow",
    "dot-live",
    "dot-loading",
    "dot-error",
    "r-camera",
    "r-card",
    "r-control",
    "tap",
    "font",
)

REQUIRED_DARK = (
    "bg",
    "card",
    "label",
    "label-2",
    "label-3",
    "fill",
    "fill-strong",
    "sep",
    "accent-text",
    "accent-tint",
    "red-text",
    "menu-bg",
    "menu-shadow",
)

TOKEN = re.compile(r"(--[a-z0-9-]+):\s*([^;]+);")
DARK_START = "@media (prefers-color-scheme: dark)"


def split_tokens(css):
    marker = css.find(DARK_START)
    if marker == -1:
        return dict(TOKEN.findall(css)), {}
    return dict(TOKEN.findall(css[:marker])), dict(TOKEN.findall(css[marker:]))


def audit(label, tokens, required):
    missing = [name for name in required if "--" + name not in tokens]
    print("{}: {} tokens, {} required".format(label, len(tokens), len(required)))
    for name in missing:
        print("  missing --{}".format(name))
    return len(missing)


def main():
    source = Path(sys.argv[1] if len(sys.argv) > 1 else "index.html")
    if not source.is_file():
        print("cannot read {}".format(source), file=sys.stderr)
        return 2

    light, dark = split_tokens(source.read_text(encoding="utf-8"))
    problems = audit("light", light, REQUIRED_LIGHT)
    problems += audit("dark", dark, REQUIRED_DARK)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
