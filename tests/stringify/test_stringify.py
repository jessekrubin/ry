from __future__ import annotations

import collections
import dataclasses
import datetime as pydt
import enum
import json
import types
import typing as t
import uuid as pyuuid

import pytest

import ry

_ORJSON_INSTALLED: bool = False
try:
    import orjson

    _ORJSON_INSTALLED = True
except ImportError:
    orjson = None  # type: ignore[assignment]

pytest_mark_skip_orjson = pytest.mark.skipif(
    not _ORJSON_INSTALLED,
    reason="orjson is not installed, skipping tests that require it",
)


def py_stringify(data: t.Any) -> bytes:
    """Convert data to a JSON string using Python's built-in json module."""
    return json.dumps(data, separators=(",", ":")).encode()


def oj_stringify(data: t.Any) -> bytes:
    """Convert data to a JSON string using orjson."""
    if orjson is None:
        msg = "orjson is not installed, cannot use oj_stringify"
        raise ImportError(msg)
    return orjson.dumps(data)


class TestStringifyRecursion:
    def _depth(self, d: dict[str, t.Any] | tuple[t.Any, ...] | list[t.Any]) -> int:
        if isinstance(d, dict) and d:
            return 1 + self._depth(next(iter(d.values())))
        if (isinstance(d, list) and d) or (isinstance(d, tuple) and d):
            return 1 + self._depth(d[0])
        return 0

    def test_stringify_recursive_dict_infinite(self) -> None:
        """Test that stringify raises `RecursionError` for recursive data structures."""
        a = {
            "k": "v",
        }
        b = {
            "a": a,
        }
        a["b"] = b  # type: ignore[assignment]
        with pytest.raises(RecursionError, match="Recursion limit reached"):
            _r = ry.stringify(a)

    def test_ry_recursion_dictionary(self) -> None:
        data: dict[str, t.Any] = {"a": 123}
        for _i in range(254):
            data = {"a": data}
        assert self._depth(data) == 255
        a = ry.stringify(data).decode()
        assert isinstance(a, str)

        with pytest.raises(RecursionError):
            _a = ry.stringify({"a": data})

    def test_recursion_tuple(self) -> None:
        data: tuple[t.Any, ...] = (123,)
        for _i in range(254):
            data = (data,)

        assert self._depth(data) == 255
        a = ry.stringify(data).decode()
        assert isinstance(a, str)

        with pytest.raises(RecursionError):
            _a = ry.stringify((data,))

    def test_recursion_list(self) -> None:
        data: list[t.Any] = [123]
        for _i in range(254):
            data = [data]
        assert self._depth(data) == 255
        a = ry.stringify(data).decode()
        assert isinstance(a, str)

        with pytest.raises(RecursionError):
            _a = ry.stringify([data])


_STRINGIFY_FNS = pytest.mark.parametrize(
    "fn", [ry.stringify, ry.JSON.stringify, ry.JSON.dumps], ids=lambda f: f.__name__
)


@_STRINGIFY_FNS
def test_stringify_dtype_output(fn: t.Any) -> None:
    data = {
        "key": "val",
        "list": [1, 2, 3],
        "dict": {"a": 1, "b": 2},
    }
    rs_bytes = fn(data)
    assert isinstance(rs_bytes, ry.Bytes)
    rs_bytes_explicit = fn(data, dtype=ry.Bytes)
    assert isinstance(rs_bytes_explicit, ry.Bytes)
    py_bytes = fn(data, dtype=bytes)
    assert isinstance(py_bytes, bytes)
    assert py_bytes == bytes(rs_bytes) == bytes(rs_bytes_explicit)


@_STRINGIFY_FNS
@pytest.mark.parametrize("dtype", [str, bytearray, memoryview, int, "bytes"])
def test_stringify_dtype_invalid(fn: t.Any, dtype: t.Any) -> None:
    with pytest.raises(TypeError, match="dtype"):
        fn({"a": 1}, dtype=dtype)


def _test_stringify_json(data: t.Any) -> None:
    """Test that stringify_json produces valid JSON strings."""
    json_bytes = ry.stringify(data)
    assert isinstance(json_bytes, ry.Bytes), "Result should be a `ry.Bytes`"

    json_str = json_bytes.decode("utf-8")

    py_res = py_stringify(data)
    ry_res = ry.stringify(data)

    try:
        json.loads(json_str)
    except json.JSONDecodeError as e:
        emsg = f"Stringified JSON is not valid: {e}"
        raise AssertionError(emsg) from e

    assert ry.parse_json(ry_res) == ry.parse_json(py_res)


def _test_stringify_json_orjson_compatible(data: t.Any) -> None:
    """Test that stringify_json produces valid JSON strings compatible with orjson."""
    if orjson is None:
        pytest.skip("orjson is not installed, skipping test")
        return
    json_bytes = ry.stringify(data)
    try:
        oj_res = oj_stringify(data)
    except TypeError as _e:
        return  # orjson does not support this data type, skip the test

    assert isinstance(json_bytes, ry.Bytes), "Result should be a `ry.Bytes`"

    json_str = json_bytes.decode("utf-8")

    try:
        orjson.loads(json_str)
    except orjson.JSONDecodeError as e:
        emsg = f"Stringified JSON is not valid for orjson: {e}"
        raise AssertionError(emsg) from e

    oj_parsed = orjson.loads(oj_res)
    ry_parsed = ry.parse_json(json_bytes)
    assert ry_parsed == oj_parsed, (
        "Parsed JSON from ry.stringify does not match orjson parsed result"
    )


def test_ellipsis() -> None:
    """Test that stringify_json raises TypeError for Ellipsis."""
    data = {"key": Ellipsis}
    res = ry.stringify(data)
    assert isinstance(res, ry.Bytes), "Result should be a `ry.Bytes`"
    assert res == b'{"key":null}', "Ellipsis should be serialized as null"


def test_inf_nan_neginf() -> None:
    """Test that stringify_json handles inf, nan, and -inf correctly."""
    data = {
        "inf": float("inf"),
        "nan": float("nan"),
        "neg_inf": float("-inf"),
    }
    json_bytes = ry.stringify(data)
    parsed = ry.parse_json(json_bytes)
    assert parsed == dict.fromkeys(data)


@pytest.mark.parametrize("fmt", [False, True])
def test_allow_inf_nan(fmt: bool) -> None:  # noqa: FBT001
    nan, inf = float("nan"), float("inf")
    data = {"vals": [inf, nan, -inf, 1.5], "x": {"y": -inf}}
    res = bytes(ry.stringify(data, allow_inf_nan=True, fmt=fmt))
    # same as python's json
    assert (
        res
        == json.dumps(
            data, separators=None if fmt else (",", ":"), indent=2 if fmt else None
        ).encode()
    )
    # round trips w/ ry.parse_json(allow_inf_nan=True)
    parsed = ry.parse_json(res, allow_inf_nan=True)
    assert repr(parsed) == repr(data)


def test_allow_inf_nan_false_default() -> None:
    data = [float("inf"), float("nan"), float("-inf")]
    assert ry.stringify(data) == b"[null,null,null]"
    assert ry.stringify(data, allow_inf_nan=False) == b"[null,null,null]"


def test_typed_dict() -> None:
    """Test that `ry.stringify` handles TypedDicts correctly."""

    class Point(t.TypedDict):
        x: int
        y: int

    data = {
        "point": Point(x=1, y=2),
        "point2": Point(x=3, y=4),
    }
    json_bytes = ry.stringify(data)
    parsed = ry.parse_json(json_bytes)
    assert parsed == {
        "point": {"x": 1, "y": 2},
        "point2": {"x": 3, "y": 4},
    }


def test_namedtuples() -> None:
    """Test that `ry.stringify` handles namedtuples correctly."""

    class Point(t.NamedTuple):
        x: int
        y: int

    data = {
        "point": Point(1, 2),
        "point2": Point(3, 4),
    }
    json_bytes = ry.stringify(data)
    parsed = ry.parse_json(json_bytes)
    assert parsed == {
        "point": [1, 2],
        "point2": [3, 4],
    }


def test_set_and_frozenset() -> None:
    """Test that `ry.stringify` handles sets correctly."""
    data = {
        "set": {1, 2, 3},
        "frozenset": frozenset({"a", "b", "c"}),
    }
    json_bytes = ry.stringify(data)
    parsed = ry.parse_json(json_bytes)
    assert isinstance(parsed, dict), "Parsed result should be a dictionary"
    assert isinstance(parsed["set"], list), "Set should be converted to a list"
    assert isinstance(parsed["frozenset"], list), (
        "Frozenset should be converted to a list"
    )
    assert set(parsed["set"]) == {1, 2, 3}, "Should be eq to original set"
    assert set(parsed["frozenset"]) == {"a", "b", "c"}, (
        "Should be eq to original frozenset"
    )


def test_uuid() -> None:
    """Test that `ry.stringify` handles UUIDs correctly as values"""
    data = {
        "py_uuid": pyuuid.UUID("88475448-f091-42ef-b574-2452952931c1"),
        "ry_uuid": ry.UUID("88475448-f091-42ef-b574-2452952931c1"),
    }
    json_bytes = ry.stringify(data)
    parsed = ry.parse_json(json_bytes)
    assert parsed == {
        "py_uuid": "88475448-f091-42ef-b574-2452952931c1",
        "ry_uuid": "88475448-f091-42ef-b574-2452952931c1",
    }


def test_uuid_keys() -> None:
    data = {
        # as keys - different namespaces bc diff keys
        pyuuid.NAMESPACE_DNS: "py",
        ry.UUID.NAMESPACE_URL: "ry",
    }
    with pytest.raises(TypeError):
        _json_bytes = ry.stringify(data)


_PYTYPES_JSON_SER = [
    "",
    1,
    1.0,
    False,
    None,
    True,
    [1, 2, 3, 4, 5],
    (1, 2, 3, 4, 5),
    (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17),
    [1, 2, 3, {"a": 1, "b": 2}],
    [],
    (),
    {"a": [1, 2, 3], "b": {"c": 4}},
    {"name": "ry", "version": "0.1.0", "features": ["fast", "reliable"]},
    {"name": "ry", "version": "0.1.0"},
    {},
    {
        "inf": float("inf"),
        "nan": float("nan"),
        "neg_inf": float("-inf"),
        "list": [1, 2, 3],
        "date": pydt.date(2023, 10, 1),
        "datetime": pydt.datetime(2023, 10, 1, 12, 0, 0),
        "time": pydt.time(12, 0, 0),
        "timedelta": pydt.timedelta(days=1, seconds=3600),
        # TODO: add tzinfo/timezone? "tzinfo": pydt.datetime.now(pydt.timezone.utc).tzinfo
    },
]


@pytest.mark.parametrize("data", _PYTYPES_JSON_SER)
@pytest_mark_skip_orjson
def test_stringify_json_data(data: t.Any) -> None:
    """Test that stringify_json produces valid JSON strings for various data types."""
    _test_stringify_json_orjson_compatible(data)


_RYTYPES_JSON_SER = {
    # std-time
    "duration": ry.Duration(secs=1),
    # uuid ~ ryo3-uuid
    "uuid": ry.UUID("88475448-f091-42ef-b574-2452952931c1"),
    # ulid ~ ryo3-ulid
    "ulid": ry.ULID("01H7Z5F8Y3V9G4J6K8D5E6F7G8"),
    # url ~ ryo3-url
    "url": ry.URL("https://example.com"),
    # http
    "headers": ry.Headers({
        "Content-Type": "application/json",
        "Accept": "application/json",
        "X-Content-Type-Options": "nosniff",
    }),
    "http-status": ry.HttpStatus(200),
    # jiff ~ ryo3-jiff
    "date": ry.date(2020, 8, 26),
    "datetime": ry.datetime(2020, 8, 26, 6, 27, 0, 0),
    "+signed_duration": ry.SignedDuration(3),
    "-signed_duration": -ry.SignedDuration(3),
    "time": ry.time(6, 27, 0, 0),
    "timespan": ry.timespan(weeks=1),
    "timestamp": ry.Timestamp.from_millisecond(1598438400000),
    "timezone": ry.TimeZone("America/New_York"),
    "zoned": ry.datetime(2020, 8, 26, 6, 27, 0, 0).in_tz("America/New_York"),
}
_EXPECTED = {
    "duration": "PT1S",
    "uuid": "88475448-f091-42ef-b574-2452952931c1",
    "ulid": "01H7Z5F8Y3V9G4J6K8D5E6F7G8",
    "url": "https://example.com/",
    "headers": {
        "accept": "application/json",
        "content-type": "application/json",
        "x-content-type-options": "nosniff",
    },
    "http-status": 200,
    "date": "2020-08-26",
    "datetime": "2020-08-26T06:27:00",
    "+signed_duration": "PT3S",
    "-signed_duration": "-PT3S",
    "time": "06:27:00",
    "timespan": "P1W",
    "timestamp": "2020-08-26T10:40:00Z",
    "timezone": "America/New_York",
    "zoned": "2020-08-26T06:27:00-04:00[America/New_York]",
}


def test_stringify_ry_types() -> None:
    """Test that `stringify` handles ry types correctly."""
    res = ry.stringify(_RYTYPES_JSON_SER, fmt=True)
    parsed = ry.parse_json(res)
    assert isinstance(parsed, dict), "Parsed result should be a dictionary"
    parsed_dict: dict[str, t.Any] = t.cast("dict[str, t.Any]", parsed)

    def _format_different() -> str:
        different_vals = {
            k: {
                "expected": _EXPECTED.get(k, f"Expected value for {k} not found"),
                "actual": v,
            }
            for k, v in parsed_dict.items()
            if _EXPECTED.get(k) != v
        }
        return "\n".join(
            f"{k}: expected `{v['expected']}`, got `{v['actual']}`"
            for k, v in different_vals.items()
        )

    assert parsed_dict == _EXPECTED, (
        f"Parsed JSON does not match expected result: \n{_format_different()}\n"
    )


def test_stringify_some_mapping() -> None:
    """Test that `stringify` handles some mapping types correctly."""
    data = {
        "key1": "value1",
        "key2": "value2",
        "key3": "value3",
    }

    class _SomeMapping(t.Mapping[str, str]):
        def __init__(self, data: dict[str, str]) -> None:
            self._data = data

        def __getitem__(self, key: str) -> str:
            return self._data[key]

        def __iter__(self) -> t.Iterator[str]:
            return iter(self._data)

        def __len__(self) -> int:
            return len(self._data)

    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    assert isinstance(parsed, dict), "Parsed result should be a dictionary"
    assert parsed == data, (
        f"Parsed JSON does not match original data: {parsed} != {data}"
    )


def test_stringify_deque() -> None:
    """Test that `stringify` handles deque correctly."""
    from collections import deque

    data = {
        "key1": "value1",
        "key2": "value2",
        "key3": deque(["a", "b", "c"]),
    }
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    assert isinstance(parsed, dict), "Parsed result should be a dictionary"
    assert parsed["key3"] == ["a", "b", "c"], (
        f"Parsed JSON does not match original deque: {parsed['key3']} != ['a', 'b', 'c']"
    )


class TestStringifyDefault:
    class _SomeSTupidCustomType:
        value: str

        def __init__(self, value: str) -> None:
            self.value = value

        def __repr__(self) -> str:
            return f"{self.__class__.__name__}({self.value})"

    def test_stringify_custom_type_no_default_throws_err(self) -> None:
        """Test that stringify raises an error for custom types without a default."""
        with pytest.raises(TypeError, match="Failed to serialize"):
            ry.stringify(self._SomeSTupidCustomType("test"))

    def test_stringify_custom_type_with_default(self) -> None:
        """Test that stringify works for custom types with a default."""

        def _default_fn(obj: t.Any) -> t.Any:
            if isinstance(obj, self._SomeSTupidCustomType):
                return obj.value
            msg = f"Cannot serialize {obj}"
            raise TypeError(msg)

        data = {
            "key1": "value1",
            "key2": self._SomeSTupidCustomType("test"),
        }
        res = ry.stringify(data, default=_default_fn, fmt=True)
        parsed = ry.parse_json(res)
        assert isinstance(parsed, dict), "Parsed result should be a dictionary"
        assert parsed["key2"] == "test", (
            f"Parsed JSON does not match original custom type: {parsed['key2']} != 'test'"
        )

    def test_stringify_default_is_not_callable(self) -> None:
        """Test that stringify raises an error if default is not callable."""
        data = {
            "key1": "value1",
            "key2": self._SomeSTupidCustomType("test"),
        }
        with pytest.raises(TypeError, match="'str' is not callable"):
            ry.stringify(data, default="poopy::not-a-callable", fmt=True)  # type: ignore[call-overload]  # ty:ignore[invalid-argument-type]


def test_stringify_dataclass() -> None:
    """Test that `stringify` handles dataclasses correctly."""

    @dataclasses.dataclass
    class _Point:
        x: int
        y: int

    data = {
        "point1": _Point(1, 2),
        "point2": _Point(3, 4),
    }
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    assert isinstance(parsed, dict), "Parsed result should be a dictionary"
    assert parsed == {
        "point1": {"x": 1, "y": 2},
        "point2": {"x": 3, "y": 4},
    }, f"Parsed JSON does not match original data: {parsed} != {data}"


def test_stringify_dataclass_with_slots_kwarg() -> None:
    @dataclasses.dataclass(slots=True)
    class _Point:
        x: int
        y: int

    data = {
        "point1": _Point(1, 2),
        "point2": _Point(3, 4),
    }
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    assert isinstance(parsed, dict), "Parsed result should be a dictionary"
    assert parsed == {
        "point1": {"x": 1, "y": 2},
        "point2": {"x": 3, "y": 4},
    }, f"Parsed JSON does not match original data: {parsed} != {data}"


def test_stringify_dataclass_with_slots_manually_added() -> None:
    """Test that `stringify` handles dataclasses with slots manually added correctly."""

    @dataclasses.dataclass
    class _Point:
        x: int
        y: int

        __slots__ = ("x", "y")

    data = {
        "point1": _Point(1, 2),
        "point2": _Point(3, 4),
    }
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    assert isinstance(parsed, dict), "Parsed result should be a dictionary"
    assert parsed == {
        "point1": {"x": 1, "y": 2},
        "point2": {"x": 3, "y": 4},
    }, f"Parsed JSON does not match original data: {parsed} != {data}"


def test_stringify_dataclass_nested() -> None:
    """Test that `stringify` handles nested dataclasses correctly."""

    @dataclasses.dataclass
    class _Point:
        x: int
        y: int

    @dataclasses.dataclass
    class _Shape:
        name: str
        point: _Point

    data = {
        "shape1": _Shape("circle", _Point(1, 2)),
        "shape2": _Shape("square", _Point(3, 4)),
    }
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    assert isinstance(parsed, dict), "Parsed result should be a dictionary"
    assert parsed == {
        "shape1": {"name": "circle", "point": {"x": 1, "y": 2}},
        "shape2": {"name": "square", "point": {"x": 3, "y": 4}},
    }


def test_stringify_non_dict_like_mapping() -> None:
    """Test that `stringify` raises an error for non-dict-like mappings."""

    class _NonDictLikeMapping(t.Mapping[str, str]):
        def __init__(self, data: dict[str, str]) -> None:
            self._data = data

        def __getitem__(self, key: str) -> str:
            return self._data[key]

        def __iter__(self) -> t.Iterator[str]:
            return iter(self._data)

        def __len__(self) -> int:
            return len(self._data)

        def keys(self) -> t.KeysView[str]:
            return self._data.keys()

        def values(self) -> t.ValuesView[str]:
            return self._data.values()

        def items(self) -> t.ItemsView[str, str]:
            return self._data.items()

    data = _NonDictLikeMapping({
        "key1": "value1",
        "key2": "value2",
    })
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    assert parsed == {
        "key1": "value1",
        "key2": "value2",
    }


def test_stringify_string_subclass() -> None:
    """Test that `stringify` handles string subclasses correctly."""

    class _MyStr(str):
        __slots__ = ()

    data = {
        "key1": _MyStr("value1"),
        "key2": _MyStr("value2"),
    }
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    assert parsed == {
        "key1": "value1",
        "key2": "value2",
    }


def test_stringify_enums() -> None:
    """Test that `ry.stringify` handles Python enums by serializing `.value`."""

    class _Color(enum.Enum):
        RED = "red"
        GREEN = "green"
        BLUE = "blue"

    class _ExitCode(enum.IntEnum):
        OK = 0
        FAIL = 1

    class _Labels(enum.StrEnum):
        jb = "jellybean"
        bobo = "beta"

    class _Perm(enum.IntFlag):
        READ = 1
        WRITE = 2

    data = {
        "enum": _Color.RED,
        "int_enum": _ExitCode.FAIL,
        "str_enum": _Labels.jb,
        "int_flag": _Perm.READ | _Perm.WRITE,
        "enum_list": [_Color.GREEN, _ExitCode.OK, _Labels.bobo],
        # TODO: support enums as keys? "enum_keyed": {Labels.jb: "x", Color.GREEN: "ok"},
    }
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    assert parsed == {
        "enum": "red",
        "int_enum": 1,
        "str_enum": "jellybean",
        "int_flag": 3,
        "enum_list": ["green", 0, "beta"],
    }


def test_stringify_set() -> None:
    """Test that `ry.stringify` handles sets by converting them to lists."""
    data = {
        "set": {1, 2, 3},
    }
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    parsed["set"] = set(parsed["set"])  # type: ignore
    assert parsed == {  # type: ignore[comparison-overlap]
        "set": {1, 2, 3},
    }


def test_stringify_frozenset() -> None:
    """Test that `ry.stringify` handles frozensets by converting them to lists."""
    data = {
        "frozenset": frozenset({"a", "b", "c"}),
    }
    res = ry.stringify(data, fmt=True)
    parsed = ry.parse_json(res)
    parsed["frozenset"] = frozenset(parsed["frozenset"])  # type: ignore
    assert parsed == {  # type: ignore[comparison-overlap]
        "frozenset": frozenset({"a", "b", "c"}),
    }


@dataclasses.dataclass
class _SortDataclass:
    zebra: int = 1
    apple: dict[str, int] = dataclasses.field(default_factory=lambda: {"b": 1, "a": 2})


@dataclasses.dataclass(slots=True)
class _SortSlotsDataclass:
    zebra: int = 1
    apple: dict[str, int] = dataclasses.field(default_factory=lambda: {"b": 1, "a": 2})


class TestStringifySortKeys:
    def test_sort_keys(self) -> None:
        data = {"b": 1, "a": {"d": [{"z": 1, "y": 2}], "c": 2}, "é": 3, "B": 4}
        res = ry.stringify(data, sort_keys=True)
        assert (
            bytes(res)
            == json.dumps(
                data, sort_keys=True, separators=(",", ":"), ensure_ascii=False
            ).encode()
        )

    def test_sort_keys_fmt(self) -> None:
        res = ry.stringify({"b": {"d": 1, "c": 2}, "a": 0}, sort_keys=True, fmt=True)
        assert (
            bytes(res) == json.dumps({"a": 0, "b": {"c": 2, "d": 1}}, indent=2).encode()
        )

    def test_sort_keys_empty(self) -> None:
        assert bytes(ry.stringify({}, sort_keys=True)) == b"{}"

    @pytest.mark.parametrize(
        "obj",
        [
            collections.OrderedDict(zebra=1, apple=2),
            collections.defaultdict(int, zebra=1, apple=2),
            collections.Counter({"zebra": 1, "apple": 2}),
        ],
        ids=lambda obj: type(obj).__name__,
    )
    def test_sort_keys_dict_subclasses(self, obj: object) -> None:
        assert bytes(ry.stringify(obj, sort_keys=True)) == b'{"apple":2,"zebra":1}'
        assert bytes(ry.stringify(obj)) == b'{"zebra":1,"apple":2}'

    def test_sort_keys_non_dict_mapping_not_sorted(self) -> None:
        obj = types.MappingProxyType({"zebra": 1, "apple": {"b": 1, "a": 2}})
        res = ry.stringify(obj, sort_keys=True)
        assert bytes(res) == b'{"zebra":1,"apple":{"a":2,"b":1}}'

    @pytest.mark.parametrize("obj", [_SortDataclass(), _SortSlotsDataclass()])
    def test_sort_keys_dataclass_fields_not_sorted(self, obj: object) -> None:
        res = ry.stringify(obj, sort_keys=True)
        assert bytes(res) == b'{"zebra":1,"apple":{"a":2,"b":1}}'

    def test_sort_keys_default(self) -> None:
        res = ry.stringify(object(), default=lambda _: {"b": 1, "a": 2}, sort_keys=True)
        assert bytes(res) == b'{"a":2,"b":1}'

    @pytest.mark.parametrize(
        "data",
        [{"a": 1, True: 2}, {True: 1, False: 2}, {"a": [{"x": {False: 1}}]}],
    )
    def test_sort_keys_requires_str_keys(self, data: dict[t.Any, t.Any]) -> None:
        with pytest.raises(TypeError, match="sort_keys requires str keys, got bool"):
            ry.stringify(data, sort_keys=True)
        assert ry.stringify(data)
