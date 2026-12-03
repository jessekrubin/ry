from __future__ import annotations

from hypothesis import assume, given
from hypothesis import strategies as st

import ry


@given(st.text())
def test_regex_repr_round_trips(pattern: str) -> None:
    try:
        r = ry.Regex(pattern)
    except ValueError:
        assume(False)
    assert eval(repr(r), {"Regex": ry.Regex}) == r
