#!/usr/bin/env python3
"""Add metadata references to generated V2Table definitions."""

from __future__ import annotations

import re
from pathlib import Path


TABLE_PATTERN = re.compile(r"^pub static TABLE_(\d{4}): V2Table = V2Table \{$")
METADATA_PATTERN = re.compile(r"^pub static TABLE_(\d{4})_METADATA: V2MetadataTable =")
METADATA_FIELD = re.compile(r"^    metadata: &super::metadata::TABLE_(\d{4})_METADATA,$")


def patch_tables(path: Path, metadata_path: Path) -> int:
    """Insert one metadata reference into every matching V2Table initializer."""
    metadata_numbers = {
        match.group(1)
        for line in metadata_path.read_text(encoding="utf-8").splitlines()
        if (match := METADATA_PATTERN.match(line)) is not None
    }
    if not metadata_numbers:
        raise ValueError(f"no metadata definitions found in {metadata_path}")

    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    output: list[str] = []
    patched: set[str] = set()
    current_table: str | None = None
    for line in lines:
        match = TABLE_PATTERN.match(line.rstrip("\n"))
        if match is not None:
            current_table = match.group(1)
        if current_table is not None and line == "    rows: phf_map! {\n":
            if current_table not in metadata_numbers:
                raise ValueError(
                    f"TABLE_{current_table} has no matching metadata definition"
                )
            output.append(
                f"    metadata: &super::metadata::TABLE_{current_table}_METADATA,\n"
            )
            patched.add(current_table)
        output.append(line)
        if line == "};\n" and current_table is not None:
            current_table = None

    if not patched:
        raise ValueError(f"no V2Table initializers found in {path}")
    if any(
        METADATA_FIELD.match(line.rstrip("\n")) is not None for line in output
    ) and len(patched) != sum(
        1 for line in output if METADATA_FIELD.match(line.rstrip("\n")) is not None
    ):
        raise ValueError("some V2Table initializers already contain metadata fields")

    path.write_text("".join(output), encoding="utf-8")
    return len(patched)


def main() -> None:
    root = Path(__file__).parent
    count = patch_tables(root / "rust" / "tables.rs", root / "rust" / "metadata.rs")
    print(f"Patched {count} V2Table metadata references")


if __name__ == "__main__":
    main()