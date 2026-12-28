"""Prints what a refresh of the weekly upstream pull request must keep of its old text.

The refresh writes the description again. What a maintainer wrote under
`## Soundness` moves under `## Checked before this refresh`, after what is
there already; Soundness itself is filled in again, as the commits are new.

    python3 .github/scripts/kept_soundness.py < OLD-DESCRIPTION
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from trusted_base import soundness_text  # noqa: E402

KEPT = "## Checked before this refresh"
WRITTEN_BY_THE_REFRESH = ("These commits are upstream's, taken as they are. "
                          "None of them changes a trusted-base path (.github/CODEOWNERS).")


def kept(old):
    before = re.search(rf"^{KEPT}\s*$(.*?)(?=^## |\Z)", old, flags=re.M | re.S)
    now = soundness_text(old).split(WRITTEN_BY_THE_REFRESH, 1)
    parts = [before[1].strip() if before else "", *(p.strip() for p in now)]
    text = "\n\n".join(p for p in parts if p)
    return f"\n{KEPT}\n\n{text}\n" if text else ""


if __name__ == "__main__":
    sys.stdout.write(kept(sys.stdin.read().replace("\r\n", "\n")))
