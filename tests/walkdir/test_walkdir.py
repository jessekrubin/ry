from __future__ import annotations

import sys
from pathlib import Path

import ry

from .walkdir_utils import mk_dir_tree


def test_walk_dir_dirpath_string(tmp_path: Path) -> None:
    dirtree = mk_dir_tree(tmp_path)
    walkdir_paths = [
        e if e != "" else "."
        for e in (
            str(f).replace(str(tmp_path), "").lstrip("/").lstrip("\\")
            for f in ry.walkdir(str(tmp_path))
        )
    ]
    walkdir_paths_set = set(walkdir_paths)
    expected = set(map(str, dirtree.dirpaths.union(dirtree.filepaths)))
    assert walkdir_paths_set == expected


def test_walk_dir_dirpath_string_collect(tmp_path: Path) -> None:
    dirtree = mk_dir_tree(tmp_path)
    walkdir_iterable = ry.walkdir(str(tmp_path))
    walkdir_list = walkdir_iterable.collect()
    assert isinstance(walkdir_list, list)
    post_collect_iter = list(walkdir_iterable)
    assert not post_collect_iter

    walkdir_paths = [
        e if e != "" else "."
        for e in (
            str(f).replace(str(tmp_path), "").lstrip("/").lstrip("\\")
            for f in walkdir_list
        )
    ]
    walkdir_paths_set = set(walkdir_paths)
    expected = set(map(str, dirtree.dirpaths.union(dirtree.filepaths)))
    assert walkdir_paths_set == expected


def test_walkdir_types(tmp_path: Path) -> None:
    _dirtree = mk_dir_tree(tmp_path)
    assert all(isinstance(e, ry.WalkDirEntry) for e in ry.walkdir(tmp_path))
    assert all(isinstance(e, ry.WalkDirEntry) for e in ry.walkdir(tmp_path).collect())
    assert all(isinstance(e, ry.WalkDirEntry) for e in ry.walkdir(tmp_path).take())


def test_walk_dir_dirpath_pathlib_path(tmp_path: Path) -> None:
    dirtree = mk_dir_tree(tmp_path)
    walkdir_paths = [
        e if e != "" else "."
        for e in (
            str(f).replace(str(tmp_path), "").lstrip("/").lstrip("\\")
            for f in ry.walkdir(tmp_path)
        )
    ]
    walkdir_paths_set = set(walkdir_paths)
    expected = set(map(str, dirtree.dirpaths.union(dirtree.filepaths)))
    assert walkdir_paths_set == expected


def test_walk_dir_dirpath_none_use_pwd(tmp_path: Path) -> None:
    dirtree = mk_dir_tree(tmp_path)
    tmp_fspath = ry.FsPath(tmp_path)
    ry.cd(tmp_fspath)
    assert tmp_fspath.equiv(ry.pwd())
    walkdir_paths = [
        e if e != "" else "."
        for e in (
            str(f).replace(str(tmp_path), "").lstrip("/").lstrip("\\")
            for f in ry.walkdir(tmp_path)
        )
    ]
    walkdir_paths_set = set(walkdir_paths)
    expected = set(map(str, dirtree.dirpaths.union(dirtree.filepaths)))
    assert walkdir_paths_set == expected


def test_walk_dir_dirpath_string_files_only(tmp_path: Path) -> None:
    dirtree = mk_dir_tree(tmp_path)
    walkdir_paths = [
        e if e != "" else "."
        for e in (
            str(f).replace(str(tmp_path), "").lstrip("/").lstrip("\\")
            for f in ry.walkdir(tmp_path, files=True, dirs=False)
        )
    ]
    walkdir_paths_set = set(walkdir_paths)
    expected = set(map(str, dirtree.filepaths))
    assert walkdir_paths_set == expected


def test_walkdir_entry_metadata_matches_std(tmp_path: Path) -> None:
    mk_dir_tree(tmp_path)
    entries = ry.walkdir(tmp_path).collect()
    assert entries
    for entry in entries:
        wd_md = entry.metadata()
        std_md = ry.symlink_metadata(entry.path)
        assert isinstance(wd_md, ry.Metadata)
        assert wd_md.file_type == std_md.file_type
        assert entry.file_type == std_md.file_type
        assert wd_md.is_dir == std_md.is_dir
        assert wd_md.is_file == std_md.is_file
        assert wd_md.is_symlink == std_md.is_symlink
        if wd_md.is_file:
            assert wd_md.len == std_md.len == entry.len
        assert wd_md.readonly == std_md.readonly
        assert wd_md.permissions == std_md.permissions
        # windows: walkdir uses the dir listing's metadata (dir times/len can differ)
        if sys.platform != "win32":
            assert wd_md.len == std_md.len == entry.len
            assert wd_md.modified == std_md.modified
            wd_d, std_d = wd_md.to_py(), std_md.to_py()
            # musl ~ std doesnt return `create` while walkdir does???
            if "created" not in std_d:
                wd_d.pop("created", None)
            assert wd_d == std_d


if __name__ == "__main__":
    mk_dir_tree(Path("../../crates/_ryo3-dev/src"))
