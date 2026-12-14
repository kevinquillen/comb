"""Generate ignored, deterministic LineEndings timing inputs without running PHP."""
import argparse
import hashlib
import json
from pathlib import Path


def retain(path, data):
    """Create a fixture or verify identical existing bytes; never overwrite conflicts."""
    if path.is_symlink():
        raise ValueError(f"Refusing symlink: {path}")
    if path.exists():
        if path.read_bytes() != data:
            raise ValueError(f"Fixture conflicts with existing bytes: {path}")
    else:
        with path.open("xb") as output:
            output.write(data)


def main():
    """Write bounded fixtures inside .artifacts and retain a compact provenance manifest."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--files", type=int, default=100)
    parser.add_argument("--lines", type=int, default=100)
    parser.add_argument("--large-lines", type=int, default=10000)
    parser.add_argument("--output", default=".artifacts/line-endings-100-smoke")
    args = parser.parse_args()
    if not 1 <= args.files <= 999 or not 1 <= args.lines <= 10000 or not 1 <= args.large_lines <= 100000:
        parser.error("files must be 1..999, lines 1..10000, large-lines 1..100000")
    repository = Path(__file__).resolve().parents[2]
    artifacts = (repository / ".artifacts").resolve()
    destination = repository / args.output
    if not artifacts.is_relative_to(repository) or not destination.resolve().is_relative_to(artifacts):
        parser.error("output must stay inside the repository .artifacts directory")
    if destination.is_symlink() or (destination / "files").is_symlink():
        parser.error("output directories must not be symlinks")
    suite = json.loads((repository / "fixtures/engine/batch-cases.json").read_text())
    header = bytes.fromhex(suite["header_hex"])
    line = bytes.fromhex(suite["line_hex"])
    source = header + line * args.lines
    large = header + line * args.large_lines
    if len(source) * args.files + len(large) > 32 * 1024 * 1024:
        parser.error("generated source total exceeds 32 MiB")
    files = destination / "files"
    names = {f"example-{index:03}.php" for index in range(1, args.files + 1)}
    if files.exists() and {p.name for p in files.glob("*.php")} - names:
        parser.error("output contains extra PHP files; select a fresh --output directory")
    manifest = dict(
        scope="Generated native timing smoke inputs, not a comparative benchmark",
        files=args.files, lines_per_file=args.lines + 1, errors_per_file=1,
        expected_total_errors=args.files, source_sha256=hashlib.sha256(source).hexdigest(),
        file_pattern=f"files/example-001.php through example-{args.files:03}.php",
        ruleset="fixtures/engine/line-endings-ruleset.xml", large_file="large.php",
        large_file_lines=args.large_lines + 1, large_file_expected_errors=1,
        large_file_sha256=hashlib.sha256(large).hexdigest(),
    )
    files.mkdir(parents=True, exist_ok=True)
    retain(destination / "manifest.json", (json.dumps(manifest, indent=2) + "\n").encode())
    for name in sorted(names):
        retain(files / name, source)
    retain(destination / "large.php", large)
    print(f"Generated/verified {args.files} files with {args.lines} echo lines each: {destination}")


if __name__ == "__main__":
    main()
