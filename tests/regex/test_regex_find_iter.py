from __future__ import annotations

import re

import pytest

import ry

_TEXTS = [
    "",
    "plain 1 2",
    "éb",
    "café 42 naïve 7",
    "日本語 x1 y22",
    "áb3",
    "🐍b🐍22🐍",
]

# empty-match patterns are the tricky part of re-doing find_iter w/ find_at
_PATTERNS = [r"[0-9b]+", r"\d*", r"", r"\b", r"(?m)^", r"$", r"🐍|", r"x?"]


@pytest.mark.parametrize("pattern", _PATTERNS)
@pytest.mark.parametrize("text", _TEXTS)
def test_find_iter_equals_find_all(pattern: str, text: str) -> None:
    r = ry.Regex(pattern)
    want = r.find_all(text)
    assert [m.span() for m in r.find_iter(text)] == want
    assert [m.span() for m in r.find_iter(text).collect()] == want
    assert [m.as_str() for m in r.find_iter(text)] == [text[a:b] for a, b in want]


@pytest.mark.parametrize("text", _TEXTS)
def test_find_iter_matches_re(text: str) -> None:
    pattern = r"[0-9b]+"
    want = [(m.span(), m.group()) for m in re.finditer(pattern, text)]
    got = [(m.span(), m.as_str()) for m in ry.Regex(pattern).find_iter(text)]
    assert got == want


def test_find_iter_take_next() -> None:
    it = ry.Regex(r"\d+").find_iter("a1 b22 c333 d4444")
    first = it.next()
    assert first is not None
    assert first.span() == (1, 2)
    assert [m.as_str() for m in it.take(2)] == ["22", "333"]
    assert [m.as_str() for m in it.collect()] == ["4444"]
    assert it.next() is None
    assert it.take(3) == []
    assert it.collect() == []
    with pytest.raises(StopIteration):
        next(it)


def test_regex_match() -> None:
    m = ry.Regex(r"\d+").find_iter("café 42").next()
    assert isinstance(m, ry.RegexMatch)
    assert m.start() == 5
    assert m.end() == 7
    assert m.span() == (5, 7)
    assert m.as_str() == "42"
    assert str(m) == "42"
    assert len(m) == 2
    assert not m.is_empty()
    assert repr(m) == "RegexMatch(start=5, end=7, text='42')"


def test_regex_match_empty() -> None:
    m = ry.Regex(r"x*").find_iter("ab").next()
    assert m is not None
    assert m.is_empty()
    assert m.span() == (0, 0)
    assert m.as_str() == ""
