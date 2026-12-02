from __future__ import annotations

import pickle
import typing as t

import pytest

import ry


def test_regex_repr_simple() -> None:
    re = ry.Regex(r"\w")
    assert repr(re) == r"Regex(r'\w')"


@pytest.mark.parametrize(
    ("pattern", "expected"),
    [
        (r"\d+\.\w", r"Regex(r'\d+\.\w')"),
        ("café", "Regex(r'café')"),
        ("it's", r"Regex('it\'s')"),
        ("a\nb", r"Regex('a\nb')"),
        ("a\tb", r"Regex('a\tb')"),
        (r"a\\", r"Regex(r'a\\')"),
        (r"\d'", r"Regex('\\d\'')"),
        ("", "Regex(r'')"),
    ],
)
def test_regex_repr_escaping(pattern: str, expected: str) -> None:
    r = ry.Regex(pattern)
    assert repr(r) == expected
    assert eval(repr(r), {"Regex": ry.Regex}) == r


class RegexOptions(t.TypedDict, total=False):
    case_insensitive: bool
    crlf: bool
    dot_matches_new_line: bool
    ignore_whitespace: bool
    line_terminator: int | str | None
    multi_line: bool
    octal: bool
    size_limit: int | None
    swap_greed: bool
    unicode: bool


def _gen_kwargs_options_gen() -> t.Generator[dict[str, t.Any], None, None]:
    bool_keys = [
        "case_insensitive",
        "crlf",
        "dot_matches_new_line",
        "ignore_whitespace",
        "multi_line",
        "octal",
        "swap_greed",
        "unicode",
    ]
    for bool_key in bool_keys:
        yield {bool_key: True}
        yield {bool_key: False}

    yield {"size_limit": 100000}
    yield {"size_limit": None}


def _gen_kwargs_options() -> list[dict[str, t.Any]]:
    return list(_gen_kwargs_options_gen())


_DEFAULT_OPTIONS = {
    "case_insensitive": False,
    "crlf": False,
    "dot_matches_new_line": False,
    "ignore_whitespace": False,
    "multi_line": False,
    "octal": False,
    "size_limit": None,
    "swap_greed": False,
    "unicode": True,
    "line_terminator": b"\n",
}


def _options_is_default(opts: dict[str, t.Any]) -> bool:
    return all(not (k in opts and opts[k] != v) for k, v in _DEFAULT_OPTIONS.items())


@pytest.mark.parametrize("kwargs", _gen_kwargs_options())
def test_regex_repr_with_options(kwargs: dict[str, t.Any]) -> None:
    re = ry.Regex(r"\w", **kwargs)
    repr_str = repr(re)

    if _options_is_default(kwargs):
        expected = r"Regex(r'\w')"
        assert repr_str == expected
        evaluated = eval(repr_str, {"Regex": ry.Regex})
        assert re == evaluated
    else:
        # Build expected kwargs string
        sorted_items = sorted(kwargs.items())
        kwargs_str = ", ".join(f"{k}={v!r}" for k, v in sorted_items)
        expected = f"Regex(r'\\w', {kwargs_str})"
        assert repr_str == expected
        evaluated = eval(repr_str, {"Regex": ry.Regex})
        assert re == evaluated


@pytest.mark.parametrize(
    "line_terminator",
    [
        None,
        *list(range(256)),
        *[bytes([i]) for i in range(256) if i != 10],
    ],
)
def test_regex_repr_line_terminator(
    line_terminator: int | bytes | None,
) -> None:
    re = ry.Regex(r"\w", line_terminator=line_terminator)
    repr_str = repr(re)
    line_terminator_pybytes = (
        bytes([line_terminator])
        if isinstance(line_terminator, int)
        else line_terminator
    )

    if (
        _options_is_default({"line_terminator": line_terminator_pybytes})
        or line_terminator is None
    ):
        expected = r"Regex(r'\w')"
        assert repr_str == expected
        evaluated = eval(repr_str, {"Regex": ry.Regex})
        assert re == evaluated
    else:
        # Build expected kwargs string
        kwargs_str = f"line_terminator={line_terminator_pybytes!r}"
        expected = f"Regex(r'\\w', {kwargs_str})"
        assert repr_str == expected
        evaluated = eval(repr_str, {"Regex": ry.Regex})
        assert re == evaluated


@pytest.mark.parametrize("kwargs", _gen_kwargs_options())
def test_regex_pickling(kwargs: dict[str, t.Any]) -> None:
    re = ry.Regex(r"\w", **kwargs)
    pickled = pickle.dumps(re)
    unpickled = pickle.loads(pickled)
    assert re == unpickled


@pytest.mark.parametrize(
    "text",
    [
        "",
        "plain 1 2",
        "éb",
        "café 42 naïve 7",
        "日本語 x1 y22",
        "áb3",
        "🐍b🐍22🐍",
    ],
)
def test_find_all_offsets_are_str_indices(text: str) -> None:
    import re

    r = ry.Regex(r"[0-9b]+")
    want = [m.span() for m in re.finditer(r"[0-9b]+", text)]
    assert r.find_all(text) == want
    assert r.find(text) == (want[0] if want else None)
    assert [text[a:b] for a, b in r.find_all(text)] == re.findall(r"[0-9b]+", text)


def test_findall_deprecated() -> None:
    r = ry.Regex(r"\d+")
    with pytest.warns(DeprecationWarning, match="find_all"):
        assert r.findall("café 42") == r.find_all("café 42")  # type: ignore[deprecated]  # ty: ignore[deprecated]


class TestRegexHash:
    def test_regex_hash(self) -> None:
        a, b = ry.Regex(r"\d+"), ry.Regex(r"\d+")
        assert a == b
        assert hash(a) == hash(b)
        assert {a: 1}[b] == 1
        assert len({a, b, ry.Regex(r"\w+")}) == 2

    def test_regex_hash_w_options(self) -> None:
        a = ry.Regex("a")
        b = ry.Regex("a", case_insensitive=True)
        assert a != b
        assert len({a, b}) == 2
        assert hash(b) == hash(ry.Regex("a", case_insensitive=True))

    def test_regex_hash_ok_w_pickle(self) -> None:
        r = ry.Regex("a", multi_line=True)
        r2 = pickle.loads(pickle.dumps(r))
        assert r2 == r
        assert hash(r2) == hash(r)
