import pytest

import ry


def test_sqlparams_typing() -> None:
    """test o the types

    mypy didn't like mixed literals with the old stub.
    """
    sql = "SELECT * FROM t WHERE a = ? AND b = ?"
    named_sql = "SELECT * FROM t WHERE a = :a AND b = :b"

    # mixed literals
    assert ry.sqlfmt(sql, [1, "x"])
    assert ry.sqlfmt(named_sql, {"a": 1, "b": "x"})
    assert ry.sqlfmt(named_sql, [("a", 1), ("b", "x")])

    # vars w/ narrow types
    ints: list[int] = [1, 2]
    named_ints: dict[str, int] = {"a": 1, "b": 2}
    inferred = {"a": 1, "b": 2}  # mypy infers dict[str, int]
    assert ry.sqlfmt(sql, ints)
    assert ry.sqlfmt(named_sql, named_ints)
    assert ry.sqlfmt(named_sql, inferred)

    # formatter
    fmt = ry.SqlFormatter()
    assert fmt.fmt(sql, [1, "x"])
    assert fmt(named_sql, named_ints)


@pytest.mark.parametrize(
    ("value", "expected"),
    [
        (None, "NULL"),
        (True, "true"),
        (False, "false"),
        ("x", "x"),
        (1, "1"),
        (2**130, str(2**130)),
        (1.0, "1.0"),
        (0.1, "0.1"),
        (1e20, "1e+20"),
    ],
)
def test_sqlparams_values(value: str | float | None, expected: str) -> None:
    assert ry.sqlfmt("SELECT ?", [value], inline=True) == f"SELECT {expected}"


def test_sqlparams_value_bad_type() -> None:
    with pytest.raises(TypeError):
        ry.sqlfmt("SELECT ?", [object()])  # type: ignore[list-item]  # ty:ignore[invalid-argument-type]
