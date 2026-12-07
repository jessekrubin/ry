from __future__ import annotations

import json
import typing as t

import pytest

from ry import Headers, __version__, parse_json, stringify

HEADERS_DICT = {
    "User-Agent": "ry-reqwest/" + __version__,
    "Accept": "*/*",
    "Accept-Encoding": "gzip, deflate, br",
    "Connection": "keep-alive",
}

HEADERS_OBJ = Headers(HEADERS_DICT)


class TestHeadersJson:
    """`ry.stringify`/`ry.parse_json` (replace `Headers.stringify`/`from_json`)"""

    def test_headers_json(self) -> None:
        json_str = stringify(HEADERS_OBJ).decode()
        assert json_str == json.dumps(
            HEADERS_OBJ.to_dict(), sort_keys=True, separators=(",", ":")
        )

    def test_headers_json_fmt(self) -> None:
        json_str = stringify(HEADERS_OBJ, fmt=True).decode()
        assert json_str == json.dumps(HEADERS_OBJ.to_dict(), indent=2, sort_keys=True)

    def test_round_trip(self) -> None:
        json_bytes = stringify(HEADERS_OBJ)
        d = parse_json(json_bytes)
        h = Headers(d)  # type: ignore[arg-type]  # ty: ignore[invalid-argument-type]
        assert h == HEADERS_OBJ
        assert len(h) == len(HEADERS_OBJ)
        assert h.keys_len() == HEADERS_OBJ.keys_len()
        assert stringify(h) == json_bytes

    def test_multi_value_round_trip(self) -> None:
        h = Headers({"set-cookie": ["b=2", "a=1"], "x": "1"})
        assert Headers(parse_json(stringify(h))) == h  # type: ignore[arg-type]  # ty: ignore[invalid-argument-type]


class TestHeadersObj:
    def test_headers_obj_repr(self) -> None:
        h = Headers({
            "Content-Type": "application/json",
            "Accept": "application/json",
        })
        evaled = eval(repr(h))
        assert isinstance(evaled, Headers)
        assert evaled == h

    def test_kwargs(self) -> None:
        h = Headers(**{
            "Content-Type": "application/json",
            "Accept": "application/json",
        })
        assert len(h) == 2
        assert h["Content-Type"] == "application/json"
        assert h["Accept"] == "application/json"

    def test_kwargs_and_dictionary(self) -> None:
        h = Headers(
            {
                "Content-Type": "application/json",
            },
            **{
                "Content-Type": "application/x-www-form-urlencoded",
                "Accept": "application/json",
            },
        )
        assert len(h) == 2
        # kwargs overwrite dictionary
        assert h["Content-Type"] == "application/x-www-form-urlencoded"
        assert h["Accept"] == "application/json"

    def test_len_and_keys_len(self) -> None:
        h = Headers({"Content-Type": "application/json", "Accept": "application/json"})
        h.append("content-Type", "application/xml")
        assert len(h) == 3
        assert h.keys_len() == 2

    def test_len_and_keys_len_clear(self) -> None:
        h = Headers({"Content-Type": "application/json", "Accept": "application/json"})
        h.append("content-Type", "application/xml")
        assert len(h) == 3
        assert h.keys_len() == 2
        h.clear()
        assert len(h) == 0
        assert h.keys_len() == 0

    def test_headers_multiple_same_key_get(self) -> None:
        h = Headers({"Content-Type": "application/json"})
        h.append("content-Type", "application/xml")
        content_type = h.get("Content-Type")
        assert content_type == "application/json"
        assert isinstance(content_type, str)

        # get via key
        content_type = h.get("content-type")
        assert content_type == "application/json"
        assert isinstance(content_type, str)

        # dump to dict and see if its the same...
        d = h.to_dict()
        expected_dict = {"content-type": ["application/json", "application/xml"]}
        assert d == expected_dict
        from_dict = Headers(d)
        assert from_dict == h

    def test_headers_multiple_same_key_get_all(self) -> None:
        h = Headers({"Content-Type": "application/json"})
        h.append("content-Type", "application/xml")
        all_content_type = h.get_all("Content-Type")
        assert all_content_type == ["application/json", "application/xml"]
        assert isinstance(all_content_type, list)

    def test_headers_pop(self) -> None:
        h = Headers({"Content-Type": "application/json"})
        h.append("Content-Type", "application/xml")
        content_type = h.pop("Content-Type")
        assert content_type == "application/json"
        assert isinstance(content_type, str)
        assert "Content-Type" not in h
        assert len(h) == 0
        assert h.keys_len() == 0

    def test_headers_keys_list(self) -> None:
        h = Headers({
            "Content-Type": "application/json",
            "Accept": "application/json",
        })
        keys = h.keys()
        assert isinstance(keys, list)
        keyset = set(keys)
        assert keyset == {"content-type", "accept"}

    def test_headers_dict_able(self) -> None:
        h = Headers({
            "Content-Type": "application/json",
            "Accept": "application/json",
        })
        d = dict(h)
        assert isinstance(d, dict)
        assert d == {
            "content-type": "application/json",
            "accept": "application/json",
        }

    def test_headers_update(self) -> None:
        h = Headers({
            "Content-Type": "application/json",
            "Accept": "application/json",
        })
        h.update({"Content-Type": "application/xml"})
        assert len(h) == 2
        assert h["Content-Type"] == "application/xml"
        assert h["Accept"] == "application/json"

    def test_and_keys_values(self) -> None:
        h = Headers({
            "Content-Type": "application/json",
            "Accept": "application/json",
        })
        keys = h.keys()
        assert isinstance(keys, list)
        keyset = set(keys)
        assert keyset == {"content-type", "accept"}
        values = h.values()
        assert isinstance(values, list)
        assert len(values) == 2
        assert set(values) == {"application/json"}

    def test_update_headers(self) -> None:
        h = Headers({
            "Content-Type": "application/json",
            "Accept": "application/json",
        })
        h.update({
            "Content-Type": "application/xml",
            "Accept": "application/xml",
        })
        assert len(h) == 2
        assert h["Content-Type"] == "application/xml"
        assert h["Accept"] == "application/xml"
        assert h.to_dict() == {
            "content-type": "application/xml",
            "accept": "application/xml",
        }

    def test_update_headers_append(self) -> None:
        h = Headers({
            "Content-Type": "application/json",
            "Accept": "application/json",
        })
        h.update(
            {
                "Content-Type": "application/xml",
                "Accept": "application/xml",
            },
            append=True,
        )
        assert len(h) == 4
        assert h["Content-Type"] == "application/json"
        assert h["Accept"] == "application/json"
        assert h.get_all("Content-Type") == ["application/json", "application/xml"]
        assert h.get_all("Accept") == ["application/json", "application/xml"]

    def test_or(self) -> None:
        h1 = Headers({"Content-Type": "application/json"})
        h2 = Headers({"Accept": "application/json"})
        h3 = h1 | h2
        assert isinstance(h3, Headers)
        assert len(h3) == 2
        assert h3.to_dict() == {
            "content-type": "application/json",
            "accept": "application/json",
        }


class TestNonAsciiHeaderValues:
    def test_str_round_trip(self) -> None:
        h = Headers({"x-a": "café"})
        assert h["x-a"] == "café"
        assert h.get("x-a") == "café"
        assert h.get_all("x-a") == ["café"]
        assert h.get_bytes("x-a") == "café".encode()

    def test_utf8_bytes_come_out_as_str(self) -> None:
        h = Headers({"x-a": "café".encode()})
        assert h["x-a"] == "café"
        assert h.get_bytes("x-a") == "café".encode()

    def test_non_utf8_bytes_decode_latin1(self) -> None:
        h = Headers({"x-a": b"caf\xe9"})
        assert h["x-a"] == "café"
        assert h.get_bytes("x-a") == b"caf\xe9"

    def test_insert_setitem_append(self) -> None:
        h = Headers()
        h["x-a"] = "café"
        h.insert("x-b", "naïve")
        h.append("x-b", "日本")
        assert h["x-a"] == "café"
        assert h.get_all("x-b") == ["naïve", "日本"]
        assert h.get_all_bytes("x-b") == ["naïve".encode(), "日本".encode()]

    def test_bytes_getters_missing(self) -> None:
        h = Headers()
        assert h.get_bytes("nope") is None
        assert h.get_all_bytes("nope") == []

    def test_to_dict_values_and_json(self) -> None:
        h = Headers({"x-a": "café", "m": ["1", "日本"]})
        assert h.to_dict() == {"x-a": "café", "m": ["1", "日本"]}
        assert parse_json(stringify(h)) == {"x-a": "café", "m": ["1", "日本"]}

    def test_repr_eval_round_trip(self) -> None:
        h = Headers({"x-a": "café", "m": ["1", "2"], "q": "a\"b'c"})
        assert (
            repr(h) == """Headers({"x-a": "café", "m": ["1", "2"], "q": "a\\"b'c"})"""
        )
        assert eval(repr(h)) == h

    def test_bad_header_name_raises_value_error(self) -> None:
        with pytest.raises(ValueError, match="invalid-header-name"):
            Headers({"bad name": "v"})

    @pytest.mark.parametrize("value", ["a\nb", "a\x00b", "café\r\n"])
    def test_control_chars_raise_value_error(self, value: str) -> None:
        with pytest.raises(ValueError, match="invalid-header-value"):
            Headers({"x-a": value})


class TestRawBytes:
    def test_pickle_and_copy_keep_raw_bytes(self) -> None:
        import copy
        import pickle

        h = Headers({"x": b"caf\xe9", "y": "café", "m": [b"\xff", "a"]})
        for h2 in (pickle.loads(pickle.dumps(h)), copy.deepcopy(h), copy.copy(h)):
            assert h2 == h
            assert h2.get_bytes("x") == b"caf\xe9"
            assert h2.get_all_bytes("m") == [b"\xff", b"a"]

    def test_get_all_bytes_non_utf8(self) -> None:
        h = Headers({"m": [b"caf\xe9", "日本"]})
        assert h.get_all("m") == ["café", "日本"]
        assert h.get_all_bytes("m") == [b"caf\xe9", "日本".encode()]

    def test_stringify_latin1(self) -> None:
        assert parse_json(stringify(Headers({"x": b"caf\xe9"}))) == {"x": "café"}

    def test_repr_escapes_unprintable(self) -> None:
        h = Headers({"x": b"\xa0\x85"})
        assert repr(h) == r'Headers({"x": "\xa0\x85"})'


class TestInputs:
    def test_mapping_inputs(self) -> None:
        import types

        class D(dict[str, str]): ...

        proxy = types.MappingProxyType({"a": "b"})
        assert Headers(proxy) == Headers({"a": "b"})
        assert Headers(D(a="b")) == Headers({"a": "b"})
        assert Headers() | proxy == Headers({"a": "b"})
        h = Headers()
        h.update(proxy)
        assert h == Headers({"a": "b"})

    def test_not_a_mapping_type_error(self) -> None:
        with pytest.raises(TypeError, match="Mapping"):
            Headers([("a", "b")])  # type: ignore[arg-type]  # ty: ignore[invalid-argument-type]

    def test_bytes_subclass(self) -> None:
        class B(bytes): ...

        h = Headers({B(b"a"): B(b"x")})  # type: ignore[dict-item]  # ty: ignore[invalid-argument-type]
        h["b"] = B(b"y")
        assert h.to_dict() == {"a": "x", "b": "y"}

    def test_iter(self) -> None:
        h = Headers({"a": "1", "b": "2"})
        assert list(iter(h)) == ["a", "b"]
        assert list(h) == ["a", "b"]


class TestUnion:
    @pytest.mark.parametrize(
        ("bad", "match"),
        [({"a b": "x"}, "invalid-header-name"), ({"a": "x\n"}, "invalid-header-value")],
    )
    def test_bad_dict_raises_value_error(self, bad: dict[str, str], match: str) -> None:
        with pytest.raises(ValueError, match=match):
            _ = Headers() | bad
        with pytest.raises(ValueError, match=match):
            _ = bad | Headers()

    def test_unsupported_type_error(self) -> None:
        with pytest.raises(TypeError):
            _ = Headers() | 1  # type: ignore[operator]  # ty: ignore[unsupported-operator]

    def test_ror(self) -> None:
        h = {"a": "1", "b": "2"} | Headers({"b": "3"})
        assert isinstance(h, Headers)
        assert h.to_dict() == {"a": "1", "b": "3"}

    def test_multi_value_kept(self) -> None:
        cookies = ["a=1", "b=2"]
        m = Headers({"set-cookie": cookies, "x": "old"})
        assert (Headers() | m).get_all("set-cookie") == cookies
        assert ({} | m).get_all("set-cookie") == cookies
        assert (Headers() | {"set-cookie": cookies}).get_all("set-cookie") == cookies
        h = Headers({"set-cookie": ["z=0"], "x": "keep"}) | Headers({
            "set-cookie": cookies
        })
        assert h.get_all("set-cookie") == cookies
        assert h["x"] == "keep"

    def test_update_multi_value_kept(self) -> None:
        h = Headers({"set-cookie": "z=0"})
        h.update(Headers({"set-cookie": ["a=1", "b=2"]}))
        assert h.get_all("set-cookie") == ["a=1", "b=2"]


class TestErrors:
    # `http::HeaderMap` max-size is 32_768 * (3/4) which is 24_576
    _MAX_ENTRIES: t.ClassVar[int] = (32_768 * 3) // 4  # 24_576
    _TOO_MANY: t.ClassVar[dict[str, str]] = {
        f"h{i}": "v" for i in range(_MAX_ENTRIES + 1)
    }

    def test_missing_key_getitem_keyerror(self) -> None:
        with pytest.raises(KeyError, match="nope"):
            _ = Headers({"a": "1"})["nope"]

    def test_missing_key_delitem_keyerror(self) -> None:
        h = Headers({"a": "1"})
        with pytest.raises(KeyError):
            del h["nope"]
        del h["a"]
        assert not h

    def test_pop(self) -> None:
        h = Headers({"a": "1", "b": "2"})
        assert h.pop("a") == "1"
        with pytest.raises(KeyError):
            h.pop("a")
        assert h.pop("a", None) is None
        assert h.pop("a", "dflt") == "dflt"
        assert h.pop("b", "dflt") == "2"
        with pytest.raises(TypeError):
            h.pop("a", 1, 2)  # type: ignore[call-overload]  # ty: ignore[no-matching-overload]

    def test_remove_missing_is_none(self) -> None:
        assert Headers().remove("nope") is None

    def test_bytes_keys_on_reads(self) -> None:
        h = Headers({"a": "1"})
        assert h[b"a"] == "1"
        assert h.get(b"a") == "1"
        assert b"a" in h
        assert h.contains_key(b"a")
        assert h.get_all(b"a") == ["1"]
        assert h.get_bytes(b"a") == b"1"
        assert h.get_all_bytes(b"a") == [b"1"]
        assert h.pop(b"a") == "1"

    @pytest.mark.parametrize("key", ["a b", b"a b", b"\xff"])
    def test_invalid_name_on_read_is_a_miss(self, key: str | bytes) -> None:
        h = Headers({"a": "1"})
        assert h.get(key) is None
        assert key not in h
        assert h.get_all(key) == []
        assert h.remove(key) is None
        with pytest.raises(KeyError):
            _ = h[key]

    def test_wrong_key_type(self) -> None:
        h = Headers()
        with pytest.raises(TypeError, match="header-name must be str or bytes"):
            h.get(1)  # type: ignore[arg-type]  # ty: ignore[invalid-argument-type]
        with pytest.raises(TypeError, match="header-name must be str or bytes"):
            h[1] = "x"  # type: ignore[index]  # ty: ignore[invalid-assignment]

    def test_wrong_value_type(self) -> None:
        with pytest.raises(TypeError, match="header-value must be str or bytes"):
            Headers()["a"] = 1  # type: ignore[assignment]  # ty: ignore[invalid-assignment]

    def test_max_entries_boundary(self) -> None:
        h = Headers({f"h{i}": "v" for i in range(self._MAX_ENTRIES)})
        assert len(h) == self._MAX_ENTRIES
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            h["one-more"] = "v"

    def test_too_many_dict(self) -> None:
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            Headers(self._TOO_MANY)

    def test_too_many_kwargs(self) -> None:
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            Headers(**self._TOO_MANY)

    def test_too_many_dict_and_kwargs(self) -> None:
        half = {f"h{i}": "v" for i in range(self._MAX_ENTRIES // 2)}
        more = {f"k{i}": "v" for i in range(self._MAX_ENTRIES // 2 + 1)}
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            Headers(half, **more)

    def test_too_many_insert_append_or_update(self) -> None:
        full = {f"h{i}": "v" for i in range(self._MAX_ENTRIES)}
        h = Headers(full)
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            h["k"] = "v"
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            h.insert("k", "v")
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            h.append("k", "v")
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            _ = h | {"k": "v"}
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            _ = {"k": "v"} | h
        with pytest.raises(OverflowError, match="header-size-limit-reached"):
            h.update({"k": "v"})

    def test_str_subclass_names(self) -> None:
        import enum

        class H(enum.StrEnum):
            CT = "content-type"

        h = Headers({H.CT: "a"})
        h[H.CT] = "b"
        h.append(H.CT, "c")
        assert h.get_all(H.CT) == ["b", "c"]
        assert H.CT in h
        assert h.pop(H.CT) == "b"

    def test_non_utf8_bytes_name_on_write(self) -> None:
        with pytest.raises(ValueError, match="invalid-header-name"):
            Headers()[b"\xff"] = "x"
        with pytest.raises(ValueError, match="invalid-header-name"):
            Headers({b"\xff": "x"})  # type: ignore[dict-item]  # ty: ignore[invalid-argument-type]

    @pytest.mark.parametrize("key", ["nope", b"nope", b"\xff"])
    def test_keyerror_holds_key(self, key: str | bytes) -> None:
        h = Headers()
        with pytest.raises(KeyError) as e:
            _ = h[key]
        assert e.value.args == (key,)
        with pytest.raises(KeyError) as e:
            del h[key]
        assert e.value.args == (key,)
        with pytest.raises(KeyError) as e:
            h.pop(key)
        assert e.value.args == (key,)

    def test_keyerror_holds_original_object(self) -> None:
        import enum

        class H(enum.StrEnum):
            NOPE = "nope"

        with pytest.raises(KeyError) as e:
            _ = Headers()[H.NOPE]
        assert e.value.args[0] is H.NOPE

    def test_lone_surrogate_name(self) -> None:
        h = Headers({"a": "1"})
        with pytest.raises(UnicodeEncodeError):
            _ = h["\ud800"]
        with pytest.raises(UnicodeEncodeError):
            h.get("\ud800")
        with pytest.raises(UnicodeEncodeError):
            h["\ud800"] = "x"
