"""Catch accidental binary distribution in docs/. This is a packaging check, not an AV scan."""

from pathlib import Path
from sys import exit


SITE = Path(__file__).resolve().parents[1] / "docs"
TEXT = {".md", ".html", ".js", ".css", ".svg", ".txt"}
ASSETS = {".png": b"\x89PNG\r\n\x1a\n", ".woff": b"wOFF", ".woff2": b"wOF2"}


def problem(site: Path, path: Path) -> str | None:
    rel = path.relative_to(site)
    if path.is_symlink():
        return "unexpected symbolic link"
    if rel.parts[0].casefold() == "downloads":
        return "remove the old download folder from the Pages source"
    if path.is_dir():
        return None
    if not path.is_file():
        return "expected a regular file"
    if rel.as_posix() == ".nojekyll" and not path.stat().st_size:
        return None
    ext = path.suffix.casefold()
    if ext in ASSETS:
        signature = ASSETS[ext]
        with path.open("rb") as stream:
            if stream.read(len(signature)) == signature:
                return None
        return "unrecognized image or font"
    if ext not in TEXT and rel.as_posix() != "CNAME":
        return "unexpected file type in website"
    try:
        text = path.read_text(encoding="utf-8-sig")
    except UnicodeDecodeError:
        return "expected UTF-8 text"
    if "\x00" in text or text.startswith(("MZ", "PK\x03\x04", "\x7fELF")):
        return "binary content in a text file"
    return None


def main() -> int:
    if SITE.is_symlink() or not (SITE / "index.html").is_file():
        print("Expected a local docs directory with index.html.")
        return 1
    issues = []
    for path in sorted(SITE.rglob("*")):
        if reason := problem(SITE, path):
            issues.append(f"{path.relative_to(SITE)} — {reason}")
    if issues:
        print("Review the Pages source before publishing.", *issues, sep="\n")
        return 1
    print("Pages packaging check passed.")
    return 0


if __name__ == "__main__":
    exit(main())
