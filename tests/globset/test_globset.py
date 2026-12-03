from __future__ import annotations

import pickle
import re

import pytest

import ry


class TestReprs:
    def test_glob_str_repr_methods(self) -> None:
        glob = ry.Glob("*.py")
        assert str(glob) == 'Glob("*.py")'
        assert repr(glob) == str(glob)
        assert glob.__module__ == "ry.ryo3"

    def test_globset_str_repr_methods(self) -> None:
        globset = ry.GlobSet("*.py", "*.txt")
        assert str(globset) == 'GlobSet("*.py", "*.txt")'
        assert str(globset) == repr(globset)
        assert globset.__module__ == "ry.ryo3"

    def test_globster_str_repr_methods(self) -> None:
        globset = ry.globster("*.py", "*.txt")
        assert str(globset) == 'Globster("*.py", "*.txt")'
        assert str(globset) == repr(globset)
        assert globset.__module__ == "ry.ryo3"


_PROBLEM_CHILDREN = [r"\*.txt", 'a"b*', r"x\\y", "it's*"]
_EVAL_GLOBALS = {"Glob": ry.Glob, "GlobSet": ry.GlobSet, "Globster": ry.Globster}


class TestReprEscaping:
    @pytest.mark.parametrize("pattern", _PROBLEM_CHILDREN)
    def test_glob_repr_evals(self, pattern: str) -> None:
        glob = ry.Glob(pattern)
        assert eval(repr(glob), _EVAL_GLOBALS) == glob

    def test_glob_repr_escapes(self) -> None:
        assert repr(ry.Glob('a"b*')) == r'Glob("a\"b*")'
        assert repr(ry.Glob(r"\*.txt")) == r'Glob("\\*.txt")'

    def test_globset_repr_evals(self) -> None:
        globset = ry.GlobSet(*_PROBLEM_CHILDREN)
        assert eval(repr(globset), _EVAL_GLOBALS).patterns == globset.patterns

    def test_globster_repr_evals(self) -> None:
        globster = ry.globster(*_PROBLEM_CHILDREN)
        assert eval(repr(globster), _EVAL_GLOBALS).patterns == globster.patterns


class TestGlob:
    def test_negative_glob_strips_bang_for_matcher(self) -> None:
        with pytest.raises(
            ValueError,
            match=re.escape(
                "negation is not allowed; use `Globster` for negative pattern(s)"
            ),
        ):
            ry.Glob("!*.txt")


class TestGlobSet:
    def test_globset_varargs_patterns(self) -> None:
        globset = ry.GlobSet("*.py", "*.txt")
        assert globset("file.py")
        assert globset("file.txt")
        assert not globset("file.exe")
        assert globset.patterns == ("*.py", "*.txt")

    def test_globset_mixed_varargs_and_sequences(self) -> None:
        globset = ry.GlobSet("*.py", ("*.txt",), ["*.md"])
        assert globset("file.py")
        assert globset("file.txt")
        assert globset("file.md")
        assert not globset("file.exe")
        assert globset.patterns == ("*.py", "*.txt", "*.md")

    def test_globset_pickle_roundtrip_preserves_globs(self) -> None:
        globset = ry.GlobSet(ry.Glob("*.PY", case_insensitive=True), "*.txt")
        s = repr(globset)
        assert s == 'GlobSet(Glob("*.PY", case_insensitive=True), "*.txt")'
        loaded = pickle.loads(pickle.dumps(globset))

        assert loaded.patterns == ("*.PY", "*.txt")
        assert loaded("file.py")
        assert loaded("file.PY")
        assert loaded("file.txt")
        assert not loaded("file.exe")


class TestGlobster:
    def test_single_globster(self) -> None:
        matcher = ry.Glob("*.py")
        assert matcher.is_match("file.py")
        assert not matcher.is_match("file.txt")

    def test_single_globster_callable(self) -> None:
        matcher = ry.Glob("*.py")
        assert matcher("file.py")
        assert not matcher("file.txt")

    def test_multiple_globsters(self) -> None:
        gset = ry.globster(["*.py", "*.txt"])
        assert gset.is_match("file.py")
        assert gset.is_match("file.txt")
        assert not gset.is_match("file.exe")

    def test_multiple_globsters_tuple(self) -> None:
        gset = ry.globster(("*.py", "*.txt"))
        assert gset.is_match("file.py")
        assert gset.is_match("file.txt")
        assert not gset.is_match("file.exe")

    def test_globster_single_string_pattern(self) -> None:
        gset = ry.globster("*.py")
        assert gset("file.py")
        assert not gset("file.txt")
        assert gset.patterns == ("*.py",)

    def test_globster_varargs_patterns(self) -> None:
        gset = ry.globster("*.py", "*.txt")
        assert gset("file.py")
        assert gset("file.txt")
        assert not gset("file.exe")
        assert gset.patterns == ("*.py", "*.txt")

    def test_globster_mixed_varargs_and_sequences(self) -> None:
        gset = ry.globster("*.py", ("*.txt",), ["!skip.txt"])
        assert gset("file.py")
        assert gset("file.txt")
        assert not gset("skip.txt")
        assert gset.patterns == ("*.py", "*.txt", "!skip.txt")

    def test_globster_class_accepts_varargs_and_sequences(self) -> None:
        gset = ry.Globster("*.py", ("*.txt",))
        assert gset("file.py")
        assert gset("file.txt")
        assert not gset("file.exe")
        assert gset.patterns == ("*.py", "*.txt")

    def test_globster_accepts_glob(self) -> None:
        glob = ry.Glob("*.PY", case_insensitive=True)
        gset = ry.globster(glob, "*.txt")
        assert gset("file.py")
        assert gset("file.PY")
        assert gset("file.txt")
        assert not gset("file.exe")
        assert gset.patterns == ("*.PY", "*.txt")

    def test_globster_accepts_globset(self) -> None:
        globset = ry.GlobSet(["*.py", "*.txt"])
        gset = ry.globster(globset, "*.md")
        assert gset("file.py")
        assert gset("file.txt")
        assert gset("file.md")
        assert not gset("file.exe")
        assert gset.patterns == ("*.py", "*.txt", "*.md")

    def test_globster_accepts_globster(self) -> None:
        inner = ry.globster("*.py", "!skip.py")
        gset = ry.globster(inner, "*.txt")
        assert gset("file.py")
        assert not gset("skip.py")
        assert gset("file.txt")
        assert not gset("file.exe")
        assert gset.patterns == ("*.py", "!skip.py", "*.txt")

    def test_globster_class_accepts_existing_matchers(self) -> None:
        glob = ry.Glob("*.py")
        globset = ry.GlobSet(["*.txt"])
        inner = ry.globster("*.md")
        gset = ry.Globster(glob, globset, inner)
        assert gset("file.py")
        assert gset("file.txt")
        assert gset("file.md")
        assert not gset("file.exe")
        assert gset.patterns == ("*.py", "*.txt", "*.md")

    def test_multiple_globsters_callable(self) -> None:
        gset = ry.globster(
            ["*.py", "*.txt"],
        )
        assert gset("file.py")
        assert gset("file.txt")
        assert gset("path/to/a/file.txt")

        assert not gset("file.PY")
        assert not gset("file.TXT")
        assert not gset("file.TxT")
        assert not gset("file.exe")

    def test_multiple_globsters_callable_fspath(self) -> None:
        gset = ry.globster(
            ["*.py", "*.txt"],
        )
        assert gset(ry.FsPath("file.py"))
        assert gset(ry.FsPath("file.txt"))
        assert gset(ry.FsPath("path/to/a/file.txt"))

        assert not gset(ry.FsPath("file.PY"))
        assert not gset(ry.FsPath("file.TXT"))
        assert not gset(ry.FsPath("file.TxT"))
        assert not gset(ry.FsPath("file.exe"))

    def test_multiple_globsters_negative(self) -> None:
        gset = ry.globster(["*.py", "!*.txt"])
        assert gset("file.py")
        assert gset("file.txt") is False
        assert not gset("path/to/a/file.txt")
        assert not gset("file.exe")

    def test_globster_ordered_last_match_wins(self) -> None:
        gset = ry.globster(["*.txt", "!keep.txt", "keep.txt"])
        assert gset("file.txt")
        assert gset("keep.txt")
        assert not gset("file.py")

    def test_globster_ordered_later_negative_wins(self) -> None:
        gset = ry.globster(["*.txt", "keep.txt", "!keep.txt"])
        assert gset("file.txt")
        assert not gset("keep.txt")
        assert not gset("file.py")

    def test_multiple_globsters_case_insensitive(self) -> None:
        globset = ry.globster(["*.py", "*.txt"], case_insensitive=True)
        assert globset("file.py")
        assert globset("file.PY")
        assert globset("file.txt")
        assert globset("file.TXT")
        assert globset("file.TxT")
        assert not globset("file.exe")

    def test_glob_paths(self) -> None:
        strings = [
            "/a",
            "/a/sub_aa",
            "/a/sub_aa/aaa",
            "/a/sub_aa/subsub",
            "/b",
            "/c",
        ]
        globber = ry.globster(
            ["/a/*", "!/a/*/*"], case_insensitive=True, literal_separator=True
        )
        matches = [el for el in strings if globber(el)]
        assert matches == [
            "/a/sub_aa",
        ]

    def test_globster_pickle_roundtrip_preserves_globs(self) -> None:
        globster = ry.globster(ry.Glob("*.PY", case_insensitive=True), "!skip.py")
        loaded = pickle.loads(pickle.dumps(globster))

        assert loaded.patterns == ("*.PY", "!skip.py")
        assert loaded("file.py")
        assert loaded("file.PY")
        assert not loaded("skip.py")
        assert not loaded("file.exe")


class TestHash:
    def test_glob_hash(self) -> None:
        a, b = ry.Glob("*.py"), ry.Glob("*.py")
        assert a == b
        assert hash(a) == hash(b)
        assert len({a, b, ry.Glob("*.txt")}) == 2
        ci = ry.Glob("*.py", case_insensitive=True)
        assert ci != a
        assert len({a, ci}) == 2

    def test_globset_eq_hash(self) -> None:
        a = ry.GlobSet("*.py", "*.txt")
        b = ry.GlobSet("*.py", "*.txt")
        assert a == b
        assert hash(a) == hash(b)
        assert {a: 1}[b] == 1
        assert a != ry.GlobSet("*.txt", "*.py")  # order matters
        assert a != ry.GlobSet("*.py", "*.txt", case_insensitive=True)

    def test_globster_eq_hash(self) -> None:
        a = ry.globster("*.py", "!keep.py")
        b = ry.globster("*.py", "!keep.py")
        assert a == b
        assert hash(a) == hash(b)
        assert {a: 1}[b] == 1
        assert a != ry.globster("*.py")
        assert ry.globster("*.py") != ry.globster("*.py", case_insensitive=True)

    @pytest.mark.parametrize(
        "obj",
        [
            ry.Glob("*.py", case_insensitive=True),
            ry.GlobSet("*.py", ry.Glob("*.TXT", case_insensitive=True)),
            ry.globster("*.py", "!keep.py", ry.Glob("*.md")),
        ],
    )
    def test_hash_survives_pickle(
        self, obj: ry.Glob | ry.GlobSet | ry.Globster
    ) -> None:
        loaded = pickle.loads(pickle.dumps(obj))
        assert loaded == obj
        assert hash(loaded) == hash(obj)
