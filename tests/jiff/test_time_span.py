from __future__ import annotations

import datetime as pydt
import functools
import itertools as it
import typing as t

import pytest

import ry

_TIMESPAN_ONES = ry.timespan(
    years=1,
    months=1,
    weeks=1,
    days=1,
    hours=1,
    minutes=1,
    seconds=1,
    milliseconds=1,
    microseconds=1,
    nanoseconds=1,
)


def test_span_fn_no_positionals_allowed() -> None:
    with pytest.raises(TypeError):
        ry.timespan(1)  # type: ignore[call-arg]  # ty: ignore[too-many-positional-arguments]


def test_span_dict(subtests: pytest.Subtests) -> None:
    def _is_typespan_key(
        val: str,
    ) -> t.TypeGuard[
        t.Literal[
            "years",
            "months",
            "weeks",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
            "microseconds",
            "nanoseconds",
        ]
    ]:
        return val in (
            "years",
            "months",
            "weeks",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
            "microseconds",
            "nanoseconds",
        )

    s = _TIMESPAN_ONES
    assert s.to_dict() == {
        "years": 1,
        "months": 1,
        "weeks": 1,
        "days": 1,
        "hours": 1,
        "minutes": 1,
        "seconds": 1,
        "milliseconds": 1,
        "microseconds": 1,
        "nanoseconds": 1,
    }
    assert len(s) == 10
    assert s.to_dict() == s.fieldwise()
    for k, v in s.to_dict().items():
        if not _is_typespan_key(k):
            emsg = f"Unexpected key in TimeSpan dict: {k}"
            raise AssertionError(emsg)
        with subtests.test(k=k):
            assert k in s
            assert s[k] == v
    assert "not-span-key" not in s


def test_span_mapping() -> None:
    s = ry.timespan(years=1, weeks=3)
    expected = {"years": 1, "weeks": 3}
    assert tuple(s.keys()) == ("years", "weeks")
    assert tuple(s) == ("years", "weeks")
    assert len(s) == 2
    assert "years" in s
    assert "months" not in s
    assert s["years"] == 1
    assert dict(s) == expected
    assert {**s} == expected
    with pytest.raises(KeyError):
        _ = s["months"]


def test_builder_pattern() -> None:
    s = (
        ry
        .TimeSpan()
        ._years(1)
        ._months(1)
        ._weeks(1)
        ._days(1)
        ._hours(1)
        ._minutes(1)
        ._seconds(1)
        ._milliseconds(1)
        ._microseconds(1)
        ._nanoseconds(1)
    )
    assert s == _TIMESPAN_ONES
    assert s.to_dict() == {
        "years": 1,
        "months": 1,
        "weeks": 1,
        "days": 1,
        "hours": 1,
        "minutes": 1,
        "seconds": 1,
        "milliseconds": 1,
        "microseconds": 1,
        "nanoseconds": 1,
    }


def test_span_to_py_timedelta() -> None:
    s = ry.timespan(hours=1)
    py_timedelta = s.to_py()
    assert isinstance(py_timedelta, pydt.timedelta)
    assert py_timedelta == pydt.timedelta(hours=1)


class TestTimeSpan:
    """General tests for `ry.TimeSpan`"""

    def test_span_negate(self) -> None:
        zdt1 = ry.date(2020, 8, 26).at(6, 27, 0, 0).in_tz("America/New_York")
        zdt2 = ry.date(2023, 12, 31).at(18, 30, 0, 0).in_tz("America/New_York")
        span = zdt2 - zdt1
        assert str(span) == "PT29341H3M"
        span_negated = -span
        assert str(span_negated) == "-PT29341H3M"

        span_inverted = ~span
        assert str(span_inverted) == "-PT29341H3M"

    def test_span_2_duration(self) -> None:
        zdt1 = ry.date(2020, 8, 26).at(6, 27, 0, 0).in_tz("America/New_York")
        zdt2 = ry.date(2023, 12, 31).at(18, 30, 0, 0).in_tz("America/New_York")
        span = zdt2 - zdt1
        duration = span.to_signed_duration(zdt2)
        assert duration == ry.SignedDuration(secs=105627780, nanos=0)


class TestTimespanFunction:
    def test_timespan_fn(self) -> None:
        ts = ry.timespan(weeks=1)
        assert str(ts) == "P1W"

    def test_timespan_overflow(self) -> None:
        max_i64 = 9_223_372_036_854_775_807
        with pytest.raises(OverflowError):
            ry.timespan(years=100, days=max_i64)


class TestTimeSpanProperties:
    """Test all the properties of the TimeSpan class

    properties:
        - is_positive
        - is_negative
        - is_zero
        - years
        - months
        - weeks
        - days
        - hours
        - minutes
        - seconds
        - milliseconds
        - microseconds
        - nanoseconds
    """

    ts = ry.TimeSpan(
        days=1,
        hours=2,
        minutes=3,
        seconds=4,
        milliseconds=5,
        microseconds=5_000,
        nanoseconds=5_000_000,
    )
    exact_ts = ry.TimeSpan(
        hours=2,
        minutes=3,
        seconds=4,
        milliseconds=5,
        microseconds=5_000,
        nanoseconds=5_000_000,
    )

    def test_is_exact(self) -> None:
        assert not self.ts.is_exact
        assert self.exact_ts.is_exact

    def test_is_absolute(self) -> None:
        assert self.ts.is_absolute
        assert self.exact_ts.is_absolute
        assert not ry.TimeSpan(days=-1).is_absolute

    def test_is_positive(self) -> None:
        assert self.ts.is_positive

    def test_is_negative(self) -> None:
        assert not self.ts.is_negative

    def test_is_zero(self) -> None:
        assert not self.ts.is_zero

    def test_years(self) -> None:
        assert self.ts.years == 0

    def test_months(self) -> None:
        assert self.ts.months == 0

    def test_weeks(self) -> None:
        assert self.ts.weeks == 0

    def test_days(self) -> None:
        assert self.ts.days == 1

    def test_hours(self) -> None:
        assert self.ts.hours == 2

    def test_minutes(self) -> None:
        assert self.ts.minutes == 3

    def test_seconds(self) -> None:
        assert self.ts.seconds == 4

    def test_milliseconds(self) -> None:
        assert self.ts.milliseconds == 5

    def test_microseconds(self) -> None:
        assert self.ts.microseconds == 5_000

    def test_nanoseconds(self) -> None:
        assert self.ts.nanoseconds == 5_000_000


class TestTimeSpanStrings:
    def test_span_repr(self) -> None:
        s = ry.timespan(years=1)
        assert repr(s) == "TimeSpan(years=1)"
        _expected_repr_full = "TimeSpan(years=1, months=0, weeks=0, days=0, hours=0, minutes=0, seconds=0, milliseconds=0, microseconds=0, nanoseconds=0)"
        assert s.repr_full() == _expected_repr_full

    def test_span_isoformat(self) -> None:
        s = ry.timespan(years=1)
        assert s.isoformat() == "P1Y"
        assert s == ry.TimeSpan.fromisoformat("P1Y")

    def test_all_ones_repr_full(self) -> None:
        assert (
            repr(_TIMESPAN_ONES)
            == "TimeSpan(years=1, months=1, weeks=1, days=1, hours=1, minutes=1, seconds=1, milliseconds=1, microseconds=1, nanoseconds=1)"
        )

    def test_span_str(self) -> None:
        s = ry.timespan(years=1)
        assert str(s) == "P1Y"
        assert f"{s}" == "P1Y"

    def test_span_str_friendly(self) -> None:
        s = ry.TimeSpan.parse("P2M10DT2H30M")
        assert s.to_string(friendly=True) == "2mo 10d 2h 30m"
        assert s.friendly() == "2mo 10d 2h 30m"
        assert f"{s:#}" == "2mo 10d 2h 30m"

        with pytest.raises(TypeError):
            assert s.to_string(True) == "2mo 10d 2h 30m"  # type: ignore[call-arg] # ty: ignore[too-many-positional-arguments] # noqa: FBT003

    def test_invalid_format_specifier(self) -> None:
        s = ry.TimeSpan.parse("P2M10DT2H30M")
        with pytest.raises(TypeError):
            assert f"{s:alien}" == "P2M10DT2H30M"

    def test_span_str_alien_or_idk_but_not_human(self) -> None:
        s = ry.TimeSpan.parse("P2M10DT2H30M")
        assert s.to_string(friendly=False) == "P2M10DT2H30M"
        assert s.to_string() == "P2M10DT2H30M"

    def test_repr_kwargs(self) -> None:
        kwarg_keys = (
            "years",
            "months",
            "weeks",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
            "microseconds",
            "nanoseconds",
        )
        for cb in it.combinations(kwarg_keys, 3):
            s = ry.timespan(**dict.fromkeys(cb, 1))

            expected_repr = "TimeSpan(" + ", ".join(f"{k}=1" for k in cb) + ")"
            assert repr(s) == expected_repr


def test_negative_spans() -> None:
    """
    use jiff::{Span, ToSpan};

    let span = -Span::new().days(5);
    assert_eq!(span.to_string(), "-P5d");

    let span = Span::new().days(5).negate();
    assert_eq!(span.to_string(), "-P5d");

    let span = Span::new().days(-5);
    assert_eq!(span.to_string(), "-P5d");

    let span = -Span::new().days(-5).negate();
    assert_eq!(span.to_string(), "-P5d");

    let span = -5.days();
    assert_eq!(span.to_string(), "-P5d");

    let span = (-5).days();
    assert_eq!(span.to_string(), "-P5d");

    let span = -(5.days());
    assert_eq!(span.to_string(), "-P5d");
    """
    span = -ry.TimeSpan()._days(5)
    assert span.to_string() == "-P5D"

    span = ry.TimeSpan()._days(5).negate()
    assert span.to_string() == "-P5D"

    span = ry.TimeSpan()._days(-5)
    assert span.to_string() == "-P5D"

    span = -ry.TimeSpan()._days(-5).negate()
    assert span.to_string() == "-P5D"

    span = ry.TimeSpan()._days(-5)
    assert span.to_string() == "-P5D"


class TestSpanAdd:
    """From the checked_add doctests"""

    def test_checked_add_root(self) -> None:
        span1 = ry.timespan(days=2, hours=23)
        span2 = ry.timespan(hours=2)
        assert span1.add(span2) == ry.timespan(days=3, hours=1)

    def test_example_rebalancing(self) -> None:
        span1 = ry.timespan(days=2, hours=23)
        span2 = ry.timespan(hours=2)
        assert span1.add(span2) == ry.timespan(days=3, hours=1)

    def test_add_with_keyword_units(self) -> None:
        span = ry.timespan(days=2, hours=23)
        assert span.add(hours=2) == ry.timespan(days=3, hours=1)

    def test_sub_with_keyword_units(self) -> None:
        span = ry.timespan(days=3, hours=1)
        assert span.sub(hours=2) == ry.timespan(days=2, hours=23)

    def test_add_with_zero_keyword_units(self) -> None:
        span = ry.timespan(days=2, hours=23)
        assert span.add(hours=0) == span

    def test_sub_with_zero_keyword_units(self) -> None:
        span = ry.timespan(days=3, hours=1)
        assert span.sub(hours=0) == span

    def test_add_with_keyword_calendar_units_requires_relative(self) -> None:
        span = ry.timespan(months=1, days=15)
        with pytest.raises(OverflowError):
            span.add(days=15)

    def test_add_rejects_positional_and_keyword_units(self) -> None:
        span = ry.timespan(days=2, hours=23)
        other = ry.timespan(hours=2)
        with pytest.raises(
            TypeError,
            match="add\\(\\) accepts either a span-like object or keyword units, not both",
        ):
            span.add(other, hours=2)  # type: ignore[call-overload]  # ty: ignore[invalid-argument-type]

    def test_sub_rejects_positional_and_keyword_units(self) -> None:
        span = ry.timespan(days=3, hours=1)
        other = ry.timespan(hours=2)
        with pytest.raises(
            TypeError,
            match="sub\\(\\) accepts either a span-like object or keyword units, not both",
        ):
            span.sub(other, hours=2)  # type: ignore[call-overload]  # ty: ignore[invalid-argument-type]

    def test_checked_add_with_relative_datetime(self) -> None:
        span1 = ry.timespan(months=1, days=15)
        span2 = ry.timespan(days=15)
        assert span1.add((span2, ry.Date(2008, 3, 1))) == ry.timespan(months=2)

        span1 = ry.timespan(months=1, days=15)
        span2 = ry.timespan(days=15)
        assert span1.add((span2, ry.Date(2008, 4, 1))) == ry.timespan(months=1, days=30)

    def test_adding_spans_with_calendar_units(self) -> None:
        span1 = ry.timespan(months=1, days=15)
        span2 = ry.timespan(days=15)
        with pytest.raises(OverflowError):
            span1.add(span2)

    def test_adding_spans_with_calendar_units_with_relative_datetime(
        self,
    ) -> None:
        # with relative datetime
        span1 = ry.timespan(months=1, days=15)
        span2 = ry.timespan(days=15)
        assert span1.add((span2, ry.Date(2008, 3, 1))) == ry.timespan(months=2)

        # but 1 month from April 1 is 30 days!
        span1 = ry.timespan(months=1, days=15)
        span2 = ry.timespan(days=15)
        assert span1.add((span2, ry.Date(2008, 4, 1))) == ry.timespan(months=1, days=30)

    def test_error_on_overflow(self) -> None:
        with pytest.raises(OverflowError):
            ry.timespan(years=19_998).add(ry.timespan(years=1))

    @pytest.mark.parametrize(
        "dur",
        [
            ry.SignedDuration.MAX,
            ry.SignedDuration.MIN,
            ry.Duration.MAX,
            pydt.timedelta.max,
            pydt.timedelta.min,
        ],
    )
    def test_huge_duration_overflow(
        self, dur: ry.SignedDuration | ry.Duration | pydt.timedelta
    ) -> None:
        """jiff#683 ~ used to panic (fixed in jiff 0.2.42)

        REF: https://github.com/BurntSushi/jiff/issues/683
        """
        span = ry.timespan(seconds=1)
        with pytest.raises(OverflowError):
            span.add(dur)
        with pytest.raises(OverflowError):
            span.sub(dur)
        with pytest.raises(OverflowError):
            span + dur
        with pytest.raises(OverflowError):
            span - dur


class TestSpanCompare:
    def test_example(self) -> None:
        """
        ```rust
        use jiff::ToSpan;

        let span1 = 3.hours();
        let span2 = 180.minutes();
        assert_eq!(span1.compare(span2)?, std::cmp::Ordering::Equal);
        // But notice that the two spans are not equal via `Eq`:
        assert_ne!(span1.fieldwise(), span2.fieldwise());
        ```
        """
        span1 = ry.timespan(hours=3)
        span2 = ry.timespan(minutes=180)
        assert span1.compare(span2) == 0

    def test_example_negative_spans_are_less_than_zero(self) -> None:
        """
        ```rust
        use jiff::ToSpan;

        let span1 = -1.second();
        let span2 = 0.seconds();
        assert_eq!(span1.compare(span2)?, std::cmp::Ordering::Less);
        ```
        """
        span1 = -ry.timespan(seconds=1)
        span2 = ry.timespan(seconds=0)
        assert span1.compare(span2) == -1

    def test_example_comparisons_take_DST_into_account(self) -> None:  # noqa: N802
        """
        ```rust
        use jiff::{ToSpan, ZonedDateTime};

        let span1 = 79.hours().minutes(10);
        let span2 = 3.days().hours(7).seconds(630);
        let span3 = 3.days().hours(6).minutes(50);

        let relative: ZonedDateTime = "2020-11-01T00-07[America/Los_Angeles]".parse()?;
        let mut spans = [span1, span2, span3];
        spans.sort_by(|s1, s2| s1.compare((s2, &relative)).unwrap());
        assert_eq!(
            spans.map(|sp| sp.fieldwise()),
            [span1.fieldwise(), span3.fieldwise(), span2.fieldwise()],
        );

        // Compare with the result of sorting without taking DST into account.
        // We can do that here since days are considered 24 hours long in all
        // cases when no relative datetime is provided:
        spans.sort_by(|s1, s2| s1.compare(s2).unwrap());
        assert_eq!(
            spans.map(|sp| sp.fieldwise()),
            [span3.fieldwise(), span1.fieldwise(), span2.fieldwise()],
        );
        ```
        """
        span1 = ry.timespan(hours=79, minutes=10)
        span2 = ry.timespan(days=3, hours=7, seconds=630)
        span3 = ry.timespan(days=3, hours=6, minutes=50)
        relative = ry.ZonedDateTime.parse("2020-11-01T00-07[America/Los_Angeles]")

        def _compare_key_relative(a: ry.TimeSpan, b: ry.TimeSpan) -> int:
            return a.compare(b, relative=relative)

        spans = [span1, span2, span3]
        spans_sorted = sorted(spans, key=functools.cmp_to_key(_compare_key_relative))
        assert spans_sorted == [span1, span3, span2]

        # Compare with the result of sorting without taking DST into account.
        # We can do that here since days are considered 24 hours long in all
        # cases when no relative datetime is provided:
        def _compare_key_no_relative(a: ry.TimeSpan, b: ry.TimeSpan) -> int:
            return a.compare(b, days_are_24_hours=True)

        spans.sort(key=lambda s: s.compare(s, days_are_24_hours=True))
        spans_sorted_no_dst = sorted(
            spans, key=functools.cmp_to_key(_compare_key_no_relative)
        )
        assert spans_sorted_no_dst == [span3, span1, span2]

    def test_compare_errs(self) -> None:
        span1 = ry.timespan(months=1)
        span2 = ry.timespan(days=30)
        relative = ry.Date(2024, 1, 1).at(1, 2, 3).in_tz("America/New_York")
        with pytest.raises(
            ValueError, match="Cannot provide relative with days_are_24_hours=True"
        ):
            span1.compare(span2, relative=relative, days_are_24_hours=True)


class TestSpanTotal:
    def test_example(self) -> None:
        """
        ```rust
        use jiff::{ToSpan, Unit};

        let span = 3.hours().minutes(10);
        assert_eq!(span.total(Unit::Second)?, 11_400.0);
        ```
        """
        span = ry.timespan(hours=3, minutes=10)
        assert span.total("second") == 11_400.0

    def test_example_24_hour_days(self) -> None:
        """
        ```rust
        use jiff::{ToSpan, Unit};

        let span = 123_456_789.seconds();
        assert_eq!(span.total(Unit::Day)?, 1428.8980208333332);
        ```
        """
        span = ry.timespan(seconds=123_456_789)
        assert span.total("day", days_are_24_hours=True) == 1428.8980208333332

    def test_example_DST_is_taken_into_account(self) -> None:  # noqa: N802
        """
        ```rust
        use jiff::{civil::date, ToSpan, Unit};

        let span = 744.hours();
        let relative = date(2024, 3, 1).in_tz("America/New_York")?;
        // Because of the short day, 744 hours is actually a little *more* than
        // 1 month starting from 2024-03-01.
        assert_eq!(span.total((Unit::Month, &relative))?, 1.0013888888888889);
        ```
        """
        span = ry.timespan(hours=744)
        relative = ry.Date(2024, 3, 1).in_tz("America/New_York")
        assert span.total("month", relative) == 1.0013888888888889

    def test_total_across_dst_fold(self) -> None:
        """jiff#685 ~ used to panic (fixed in jiff 0.2.42)

        REF: https://github.com/BurntSushi/jiff/issues/685
        """
        z = ry.date(2024, 11, 3).at(1, 50, 0, 0).in_tz("America/New_York")
        # fall-back day is 25 hours (stupid DST)
        assert ry.timespan(minutes=10).total("day", relative=z) == 10 / (25 * 60)
        assert ry.timespan(minutes=10).round("day", relative=z) == ry.timespan()
        z2 = z.add(minutes=10)
        assert z.until(z2, largest="day") == ry.timespan(minutes=10)
        assert z2.until(z, largest="day") == ry.timespan(minutes=-10)

    def test_cannot_provide_relative_and_days_are_24_hours(self) -> None:  # noqa: N802
        span = ry.timespan(hours=744)
        relative = ry.Date(2024, 3, 1).in_tz("America/New_York")
        with pytest.raises(
            ValueError, match="Cannot provide relative with days_are_24_hours=True"
        ):
            span.total("month", relative, days_are_24_hours=True)

    def test_example_infallible_sorting(self) -> None:
        span1 = ry.timespan(hours=79, minutes=10)
        span2 = ry.timespan(days=3, hours=7, seconds=630)
        span3 = ry.timespan(days=3, hours=6, minutes=50)
        relative = ry.ZonedDateTime.parse("2020-11-01T00-07[America/Los_Angeles]")
        spans = [
            (span1, span1.total("day", relative)),
            (span2, span2.total("day", relative)),
            (span3, span3.total("day", relative)),
        ]
        spans_sorted = sorted(spans, key=lambda x: x[1])
        assert [x[0] for x in spans_sorted] == [span1, span3, span2]
        spans = [
            (span1, span1.total("day", days_are_24_hours=True)),
            (span2, span2.total("day", days_are_24_hours=True)),
            (span3, span3.total("day", days_are_24_hours=True)),
        ]
        spans_sorted_no_dst = sorted(spans, key=lambda x: x[1])
        assert [x[0] for x in spans_sorted_no_dst] == [span3, span1, span2]


class TestSpanReplace:
    def test_replace(self) -> None:
        replacements = {
            "years": 2,
            "months": 2,
            "weeks": 2,
            "days": 2,
            "hours": 2,
            "minutes": 2,
            "seconds": 2,
            "milliseconds": 2,
            "microseconds": 2,
            "nanoseconds": 2,
        }

        key_selections = (
            ("years", "days", "nanoseconds"),
            ("months", "weeks", "hours", "microseconds"),
            ("weeks", "minutes", "seconds", "milliseconds"),
            ("days", "hours", "minutes", "seconds", "milliseconds"),
            ("years", "months", "weeks", "days", "hours", "minutes", "seconds"),
            ("years", "months", "weeks", "days", "hours", "minutes", "seconds"),
            tuple(replacements.keys()),
        )
        # random select some of the keys...
        for keys in key_selections:
            s = ry.timespan()
            r = s.replace(**{k: replacements[k] for k in keys})
            expected = {**s.to_dict(), **{k: replacements[k] for k in keys}}
            assert r.to_dict() == expected
            assert s != r


class TestSpanArithmetic:
    # ==== ABS ====
    def test_abs_positive(self) -> None:
        s = ry.timespan(days=5)
        assert abs(s) == s
        assert s.abs() == s

    def test_abs_negative(self) -> None:
        s = ry.timespan(days=-5)
        assert abs(s) == ry.timespan(days=5)
        assert s.abs() == ry.timespan(days=5)

    def test_abs_zero(self) -> None:
        s = ry.timespan()
        assert abs(s) == s
        assert s.abs() == s

    # ==== SIGNUM ====
    @pytest.mark.parametrize(
        ("span", "expected"),
        [
            (ry.timespan(days=5), 1),
            (ry.timespan(days=-5), -1),
            (ry.timespan(), 0),
        ],
    )
    def test_signum(self, span: ry.TimeSpan, expected: int) -> None:
        assert span.signum() == expected

    # ==== ADD ====
    def test_add(self) -> None:
        s1 = ry.timespan(days=1, hours=12)
        s2 = ry.timespan(hours=13, minutes=30)
        s3 = s1 + s2
        assert s3 == ry.timespan(days=2, hours=1, minutes=30)

    # ==== SUB ====
    def test_sub(self) -> None:
        s1 = ry.timespan(days=2, hours=1, minutes=30)
        s2 = ry.timespan(hours=13, minutes=30)
        s3 = s1 - s2
        assert s3 == ry.timespan(days=1, hours=12)


@pytest.mark.parametrize("unit", ["year", "month", "week", "day"])
def test_span_total_zero_calendar_unit(unit: t.Any) -> None:
    # jiff#668 (fixed in jiff 0.2.39)
    # PANICKED ~ zero span + calendar unit panicked
    # REFS:
    # - issue: https://github.com/BurntSushi/jiff/issues/668
    # - pr: https://github.com/BurntSushi/jiff/pull/667
    assert ry.TimeSpan().total(unit, relative=ry.date(2020, 1, 1)) == 0.0


@pytest.mark.parametrize(
    ("s", "expected"),
    [
        ("175307617h 1m", "PT175307616H61M"),
        ("175307617h 1m ago", "-PT175307616H61M"),
        ("200000000h 30m", "PT175307616H1481543070M"),
        ("200000000:30:00", "PT175307616H1481543070M"),
        ("10518456961m 1s", "PT10518456960M61S"),
        ("631107417601s 1ms", "PT631107417601.001S"),
        ("PT175307617h1m", "PT175307616H61M"),
    ],
)
def test_span_parse_large_carry(s: str, expected: str) -> None:
    # jiff#660 (fixed in jiff 0.2.39)
    # REFS:
    # - issue: https://github.com/BurntSushi/jiff/issues/660
    # - pr: https://github.com/BurntSushi/jiff/pull/662
    assert str(ry.TimeSpan.parse(s)) == expected
