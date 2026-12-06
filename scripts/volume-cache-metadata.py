"""N2: read-only metadata census; never print account IDs, paths, or values."""
import argparse
import json
import shutil
import tempfile
from contextlib import contextmanager, closing
import re
import sqlite3
import sys
from pathlib import Path

KNOWN_TABLES = {"meta", "settings", "user_settings", "audio_context_settings",
                "voice_settings", "local_volumes", "store"}
KEYS = ("audio_context_settings", "settings-proto", "settings_proto",
        "user_settings", "user_settings_proto", "preloaded_user_settings",
        "voice_settings", "local_volumes", "local_volume", "stream_volumes")
PATTERNS = ("*audio_context*", "*volume*", "*settings*proto*", "*voice_settings*")

def quote_identifier(name):
    return '"' + name.replace('"', '""') + '"'

class SnapshotUnavailable(Exception):
    pass


def stamp(path):
    if path.is_symlink() or getattr(path, "is_junction", lambda: False)():
        raise SnapshotUnavailable("linked_source")
    try:
        info = path.stat()
    except FileNotFoundError:
        return None
    if not path.is_file():
        raise SnapshotUnavailable("not_regular_file")
    return (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns)


@contextmanager
def open_metadata(path, wal_copy):
    wal = path.with_name(path.name + "-wal")
    journal = path.with_name(path.name + "-journal")
    if journal.exists():
        raise SnapshotUnavailable("rollback_journal_skipped")
    if not wal_copy:
        if wal.exists() and wal.stat().st_size:
            raise SnapshotUnavailable("nonempty_wal_skipped")
        with closing(sqlite3.connect(path.resolve().as_uri() + "?mode=ro&immutable=1", uri=True)) as db:
            yield db
        return

    # Operator must keep every Discord process stopped. Metadata checks
    # detect ordinary concurrent changes, not a transactional snapshot
    # of a live writer. Do not copy SHM: SQLite rebuilds it in temp only.
    before = (stamp(path), stamp(wal), stamp(journal))
    if before[0] is None or before[2] is not None:
        raise SnapshotUnavailable("source_not_stable")
    with tempfile.TemporaryDirectory(prefix="sunbird-volume-cache-") as directory:
        copy = Path(directory) / "cache.sqlite"
        shutil.copyfile(path, copy)
        if before[1] is not None and before[1][2] > 0:
            shutil.copyfile(wal, copy.with_name(copy.name + "-wal"))
        if before != (stamp(path), stamp(wal), stamp(journal)):
            raise SnapshotUnavailable("source_changed")
        # No immutable=1 here: committed WAL frames must be visible.
        # SQLite may create SHM in this temporary directory only.
        with closing(sqlite3.connect(copy.resolve().as_uri() + "?mode=ro", uri=True)) as db:
            yield db
        if before != (stamp(path), stamp(wal), stamp(journal)):
            raise SnapshotUnavailable("source_changed")


def census(root, wal_copy=False):
    root = Path(root)
    result = {"mode": ("temporary-copy-read-only; WAL included" if wal_copy
                       else "immutable-read-only; checkpointed database only"), "accounts": []}
    store = root / "store"
    if not store.is_dir():
        result["status"] = "store_missing"
        return result
    paths = sorted(p / "cache.sqlite" for p in store.iterdir()
                   if p.is_dir() and not p.is_symlink() and re.fullmatch(r"[1-9][0-9]{0,19}", p.name)
                   and (p / "cache.sqlite").is_file())
    result["cache_count"] = len(paths)
    for i, path in enumerate(paths[:16], 1):
        row = {"cache": i}
        result["accounts"].append(row)
        try:
            if path.is_symlink() or getattr(path.parent, "is_junction", lambda: False)():
                row["status"] = "linked_path_skipped"
                continue
            with open_metadata(path, wal_copy) as db:
                db.execute("PRAGMA query_only=ON")
                db.execute("PRAGMA trusted_schema=OFF")
                tables = db.execute(
                    "SELECT name FROM sqlite_schema WHERE type='table' "
                    "AND upper(ltrim(sql)) LIKE 'CREATE TABLE %' "
                    "AND name NOT LIKE 'sqlite_%' ORDER BY name"
                ).fetchall()
                row["table_count"] = len(tables)
                row["known_tables"] = sorted(n for (n,) in tables if n in KNOWN_TABLES)
                matches = []
                for j, (name,) in enumerate(tables[:128], 1):
                    table = quote_identifier(name)
                    columns = {r[1] for r in db.execute(f"PRAGMA table_info({table})")}
                    if not {"k", "v"}.issubset(columns):
                        continue
                    item = {"table": name if name in KNOWN_TABLES else f"table_{j}"}
                    item["exact_keys"] = [key for key in KEYS if db.execute(
                        f"SELECT 1 FROM {table} WHERE k=? LIMIT 1", (key,)
                    ).fetchone()]
                    item["key_patterns_present"] = [pattern for pattern in PATTERNS if db.execute(
                        f"SELECT 1 FROM {table} WHERE lower(k) GLOB ? LIMIT 1", (pattern,)
                    ).fetchone()]
                    if item["exact_keys"] or item["key_patterns_present"] or name in KNOWN_TABLES:
                        matches.append(item)
                row["tables_truncated"] = len(tables) > 128
                row["matches"] = matches
                row["status"] = "ok"
        except SnapshotUnavailable as exc:
            row.clear()
            row.update(cache=i, status=str(exc))
        except (OSError, sqlite3.Error) as exc:
            row.clear()
            row.update(cache=i, status=type(exc).__name__)
    result["caches_truncated"] = len(paths) > 16
    return result

if __name__ == "__main__":
    try:
        parser = argparse.ArgumentParser(description="Metadata census; Discord must be closed")
        parser.add_argument("root")
        parser.add_argument("--wal-copy", action="store_true",
                            help="inspect a temporary copy of the database and WAL")
        args = parser.parse_args()
        print(json.dumps(census(args.root, args.wal_copy), indent=2))
    except (OSError, sqlite3.Error) as exc:
        print(json.dumps({"status": type(exc).__name__}))
        sys.exit(1)
