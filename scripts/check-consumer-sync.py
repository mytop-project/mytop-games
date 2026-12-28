#!/usr/bin/env python3
"""Reject consumer tests that substitute a different sync dependency family."""
import re
import sys
import tomllib
from pathlib import Path


def sync_revision(lock):
    prefix = "git+https://github.com/mytop-project/mytop-sync?"
    pattern = re.compile(re.escape(prefix) + r"rev=([0-9a-f]{40})#\1")
    revisions = set()
    for package in tomllib.loads(Path(lock).read_text())["package"]:
        source = package.get("source", "")
        if source.startswith(prefix):
            match = pattern.fullmatch(source)
            if not match:
                raise ValueError(f"{lock}: sync must be pinned by exact revision, not a tag or branch")
            revisions.add(match.group(1))
    if len(revisions) != 1:
        raise ValueError(f"{lock}: expected one exact sync family; found {len(revisions)}")
    return revisions.pop()


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("usage: check-consumer-sync.py library/Cargo.lock consumer/Cargo.lock")
    library, consumer = map(sync_revision, sys.argv[1:])
    if library != consumer:
        raise SystemExit(f"Sync family mismatch: library {library}; consumer {consumer}")
    print(f"Exact coherent sync revision: {library}")
