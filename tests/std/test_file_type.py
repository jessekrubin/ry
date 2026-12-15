import os
import sys
import typing as t
from pathlib import Path

import pytest

import ry


@pytest.mark.parametrize(
    ("input_str", "expected"),
    [
        # file
        ("file", "file"),
        ("f", "file"),
        # dir
        ("dir", "dir"),
        ("d", "dir"),
        ("directory", "dir"),
        # symlink
        ("symlink", "symlink"),
        ("link", "symlink"),
        ("s", "symlink"),
        ("l", "symlink"),
        # unix
        ("block-device", "block-device"),
        ("char-device", "char-device"),
        ("fifo", "fifo"),
        ("socket", "socket"),
        # windows
        ("symlink-dir", "symlink-dir"),
        ("symlink-file", "symlink-file"),
        # unknown
        ("unknown", "unknown"),
    ],
)
def test_file_type(
    input_str: t.Literal["file", "dir", "symlink"], expected: str
) -> None:
    ob = ry.FileType(input_str)
    assert isinstance(ob, ry.FileType)
    assert str(ob) == expected
    assert ob.is_dir == (expected == "dir")
    assert ob.is_file == (expected == "file")
    assert ob.is_symlink == (expected in ("symlink", "symlink-dir", "symlink-file"))
    assert ob.is_block_device == (expected == "block-device")
    assert ob.is_char_device == (expected == "char-device")
    assert ob.is_fifo == (expected == "fifo")
    assert ob.is_socket == (expected == "socket")
    assert ob.is_symlink_dir == (expected == "symlink-dir")
    assert ob.is_symlink_file == (expected == "symlink-file")
    assert ob.is_unknown == (expected == "unknown")
    assert eval(repr(ob), {"FileType": ry.FileType}) == ob


def test_file_type_invalid() -> None:
    with pytest.raises(ValueError, match="invalid file type string: invalid"):
        ry.FileType("invalid")  # type: ignore[arg-type]  # ty:ignore[invalid-argument-type]


def test_file_type_eq_by_kind() -> None:
    assert ry.FileType("d") == ry.FileType("dir") == ry.FileType("directory")
    assert ry.FileType("file") != ry.FileType("dir")
    assert ry.FileType("symlink-dir") != ry.FileType("symlink")


def test_file_type_from_fs_matches_constructed(tmp_path: Path) -> None:
    f = tmp_path / "f.txt"
    f.write_text("hi")
    (tmp_path / "d").mkdir()
    assert ry.metadata(f).file_type == ry.FileType("file")
    assert ry.metadata(tmp_path / "d").file_type == ry.FileType("dir")


def test_file_type_hashable() -> None:
    assert hash(ry.FileType("d")) == hash(ry.FileType("dir"))
    assert len({ry.FileType("f"), ry.FileType("file"), ry.FileType("dir")}) == 2


def test_symlink_file_types(tmp_path: Path) -> None:
    d = tmp_path / "d"
    d.mkdir()
    f = tmp_path / "f.txt"
    f.write_text("x")
    try:
        os.symlink(d, tmp_path / "ld", target_is_directory=True)
        os.symlink(f, tmp_path / "lf")
    except OSError:
        pytest.skip("can't create symlinks")
    ld = ry.symlink_metadata(tmp_path / "ld").file_type
    lf = ry.symlink_metadata(tmp_path / "lf").file_type
    if sys.platform == "win32":
        assert (str(ld), str(lf)) == ("symlink-dir", "symlink-file")
    else:
        assert (str(ld), str(lf)) == ("symlink", "symlink")
    assert ld.is_symlink
    assert lf.is_symlink
    assert not ld.is_dir
    assert not lf.is_file
    assert ry.symlink_metadata(tmp_path / "ld").is_symlink
