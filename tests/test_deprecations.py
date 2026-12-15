import re
import warnings
from pathlib import Path

import pytest

import ry


def _deprecation_message(
    old: str, new: str, removal_version: str, *, escape: bool = True
) -> str:
    msg = f"`{old}` is deprecated; use `{new}` instead [removal: {removal_version}]"
    return re.escape(msg) if escape else msg


def test_deprecation_msg() -> None:
    assert (
        _deprecation_message("old_func", "new_func", "v0.1.0", escape=False)
        == "`old_func` is deprecated; use `new_func` instead [removal: v0.1.0]"
    )


class TestDeprecationWarningEg:
    def _deprecated_fn(self) -> None:
        msg = _deprecation_message(
            "ry.deprecated_fn", "ry.new_fn", "v0.1.0", escape=False
        )
        warnings.warn(msg, DeprecationWarning, stacklevel=1)

    def test_deprecated_fn_warning(self) -> None:
        with pytest.warns(
            DeprecationWarning,
            match=_deprecation_message("ry.deprecated_fn", "ry.new_fn", "v0.1.0"),
        ):
            self._deprecated_fn()


class TestFsStrDeprecations:
    def test_read_text(self, tmp_path: Path) -> None:
        p = tmp_path / "a.txt"
        p.write_text("hi")
        with pytest.warns(
            DeprecationWarning,
            match=_deprecation_message("ry.read_text", "ry.read_str", "v0.0.118"),
        ):
            assert ry.read_text(p) == "hi"  # type: ignore[deprecated]  # ty: ignore[deprecated]  # pyrefly: ignore[deprecated]

    def test_read_to_string(self, tmp_path: Path) -> None:
        p = tmp_path / "a.txt"
        p.write_text("hi")
        with pytest.warns(
            DeprecationWarning,
            match=_deprecation_message("ry.read_to_string", "ry.read_str", "v0.0.118"),
        ):
            assert ry.read_to_string(p) == "hi"  # type: ignore[deprecated]  # ty: ignore[deprecated]  # pyrefly: ignore[deprecated]

    def test_write_text(self, tmp_path: Path) -> None:
        p = tmp_path / "a.txt"
        with pytest.warns(
            DeprecationWarning,
            match=_deprecation_message("ry.write_text", "ry.write_str", "v0.0.118"),
        ):
            assert ry.write_text(p, "hi") == 2  # type: ignore[deprecated]  # ty: ignore[deprecated]  # pyrefly: ignore[deprecated]
        assert p.read_text() == "hi"

    @pytest.mark.anyio
    async def test_read_to_string_async(self, tmp_path: Path) -> None:
        p = tmp_path / "a.txt"
        p.write_text("hi")
        with pytest.warns(
            DeprecationWarning,
            match=_deprecation_message(
                "ry.read_to_string_async", "ry.read_str_async", "v0.0.118"
            ),
        ):
            coro = ry.read_to_string_async(p)  # type: ignore[deprecated]  # ty: ignore[deprecated]  # pyrefly: ignore[deprecated]
        assert await coro == "hi"

    @pytest.mark.anyio
    async def test_write_string_async(self, tmp_path: Path) -> None:
        p = tmp_path / "a.txt"
        with pytest.warns(
            DeprecationWarning,
            match=_deprecation_message(
                "ry.write_string_async", "ry.write_str_async", "v0.0.118"
            ),
        ):
            coro = ry.write_string_async(p, "hi")  # type: ignore[deprecated]  # ty: ignore[deprecated]  # pyrefly: ignore[deprecated]
        assert await coro == 2
        assert p.read_text() == "hi"
