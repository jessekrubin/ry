from __future__ import annotations

import datetime as pydt
from typing import TYPE_CHECKING

import ry

if TYPE_CHECKING:
    from pathlib import Path


def test_metadata() -> None:
    this_filepath = __file__
    md = ry.metadata(this_filepath)
    assert isinstance(md, ry.Metadata)
    d = md.to_py()
    assert "file_type" in d
    assert isinstance(d["file_type"], str)
    assert d["file_type"] == "file"
    assert isinstance(d["len"], int)
    assert isinstance(d["readonly"], bool)
    assert isinstance(d["accessed"], pydt.datetime)
    if "created" in d:  # created may not be available on all platforms
        assert isinstance(d["created"], pydt.datetime)
    assert isinstance(d["modified"], pydt.datetime)


def test_metadata_to_py_file_type_dir(tmp_path: Path) -> None:
    assert ry.metadata(tmp_path).to_py()["file_type"] == "dir"
    assert str(ry.metadata(tmp_path).file_type) == "dir"
