from __future__ import annotations

import concurrent.futures
import os
from typing import TYPE_CHECKING

import ry

if TYPE_CHECKING:
    from pathlib import Path

    from ry.ryo3 import DirEntry

# this files  dirpath
PWD = os.path.dirname(os.path.abspath(__file__))


def test_read_dir() -> None:
    items = os.listdir(PWD)

    for direntry in ry.read_dir(PWD):
        basename = os.path.basename(direntry)
        assert basename in items
        assert isinstance(direntry.metadata(), ry.Metadata)
        assert isinstance(direntry.file_type(), ry.FileType)
        assert isinstance(direntry.filename, str)


def test_read_dir_concurrent() -> None:
    i = ry.read_dir(PWD)

    total = len(os.listdir(PWD))

    def _process_direntry() -> DirEntry:
        de = next(i)
        assert isinstance(de.__fspath__(), str)  # dummy check thing  # noqa: PLC2801
        return de

    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as executor:
        # Submit the task to the executor
        futs = [executor.submit(_process_direntry) for _ in range(total)]
        res = [f.result() for f in futs]
        assert len(res) == total


def test_read_dir_repr_escaping(tmp_path: Path) -> None:
    def _inner_test(r: str, name: str) -> str:
        assert r.startswith(f"{name}(")
        assert r.endswith(")")
        return eval(r[len(name) + 1 : -1])  # type: ignore[no-any-return]

    d = tmp_path / "it's"
    d.mkdir()
    fname = "a'b"
    (d / fname).write_text("x")
    rd = ry.read_dir(d)
    assert _inner_test(repr(rd), "ReadDir") == str(d)
    (entry,) = list(rd)
    assert _inner_test(repr(entry), "DirEntry") == str(d / fname)
