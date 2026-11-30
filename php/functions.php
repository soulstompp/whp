<?php
// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
//
// The Whp\ functions in plain PHP, as whp runs them built in. Each stage takes its options and
// gives a one-argument callable that, given any iterable, gives a generator, so stages follow one
// another through the pipe operator:
//
//     $orders |> filter(fn($o) => $o->paid) |> map(fn($o) => $o->total) |> take(10)
//
// A generator asks its source for the next element only when it is asked for one, and keys are
// kept. Whp\array_map() and Whp\array_filter() are PHP's own built-ins wherever those give an
// answer, and the generator of map() or filter() where they refuse: one iterable that is not an
// array. Require whp.php rather than this file.
namespace Whp;

/** Each key with $f of its value, $f called as each element is asked for. */
function map(callable $f): \Closure
{
    return static function (iterable $xs) use ($f): \Generator {
        foreach ($xs as $k => $v) {
            yield $k => $f($v);
        }
    };
}

/** Each key and value whose $f($value) is true, or without $f each value that is. */
function filter(?callable $f = null): \Closure
{
    return static function (iterable $xs) use ($f): \Generator {
        foreach ($xs as $k => $v) {
            if ($f === null ? $v : $f($v)) {
                yield $k => $v;
            }
        }
    };
}

/** The first $n keys and values: the source is never asked for one more, nor begun for none. */
function take(int $n): \Closure
{
    return static function (iterable $xs) use ($n): \Generator {
        if ($n <= 0) {
            return;
        }
        foreach ($xs as $k => $v) {
            yield $k => $v;
            if (--$n <= 0) {
                return;
            }
        }
    };
}

/**
 * PHP's array_map() wherever it gives an answer; given one Traversable that is not an array, the
 * generator map($callback) gives over it.
 */
function array_map(mixed ...$args): mixed
{
    if (\count($args) === 2) {
        $callback = \array_key_exists(0, $args) ? $args[0] : ($args['callback'] ?? null);
        $array = \array_key_exists(1, $args) ? $args[1] : ($args['array'] ?? null);
        if ($callback !== null && $array instanceof \Traversable && \is_callable($callback)) {
            return Twin\mapped($array, $callback);
        }
    }
    return \array_map(...$args);
}

/**
 * PHP's array_filter() wherever it gives an answer; given a Traversable that is not an array, the
 * generator filter($callback) gives over it, with array_filter()'s modes.
 */
function array_filter(mixed ...$args): mixed
{
    $n = \count($args);
    if ($n >= 1 && $n <= 3) {
        $array = \array_key_exists(0, $args) ? $args[0] : ($args['array'] ?? null);
        $callback = \array_key_exists(1, $args) ? $args[1] : ($args['callback'] ?? null);
        $mode = \array_key_exists(2, $args) ? $args[2] : ($args['mode'] ?? 0);
        if ($array instanceof \Traversable && \is_int($mode) && ($callback === null || \is_callable($callback))) {
            return Twin\filtered($array, $callback, $mode);
        }
    }
    return \array_filter(...$args);
}

namespace Whp\Twin;

/** map()'s generator over $xs, for Whp\array_map(). */
function mapped(iterable $xs, callable $f): \Generator
{
    foreach ($xs as $k => $v) {
        yield $k => $f($v);
    }
}

/** filter()'s generator over $xs with array_filter()'s $mode, for Whp\array_filter(). */
function filtered(iterable $xs, ?callable $f, int $mode): \Generator
{
    foreach ($xs as $k => $v) {
        if ($f === null ? $v : ($mode === \ARRAY_FILTER_USE_KEY ? $f($k) : ($mode === \ARRAY_FILTER_USE_BOTH ? $f($v, $k) : $f($v)))) {
            yield $k => $v;
        }
    }
}
