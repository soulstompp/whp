<?php
// An assertion written with no description is described by the call as PHP writes it back from
// what it read: its own spacing, quoting and parentheses, names and constants as written. Each
// assertion here fails before its call of g() runs, so nothing in it is evaluated.
function g(...$x) { return false; }
function d(Closure $c) {
    try {
        $c();
    } catch (AssertionError $e) {
        echo $e->getMessage(), "\n";
    }
}
// Operators: spaced, `and` and `or` as `&&` and `||`, `<>` as `!=`, parentheses only where needed.
d(fn() => assert(false && g($a>1, $a  ===   2, $a and $b, $a or $b, $a xor $b, $a <> $b)));
d(fn() => assert(false && g(($a + 1) * 2, $a + 1 * 2, 1 - (2 - 3), (1 - 2) - 3, ((($a))))));
d(fn() => assert(false && g(2 ** (3 ** 2), (2 ** 3) ** 2, -2 ** 2, (-2) ** 2, -$a ** 2)));
d(fn() => assert(false && g(($a == $b) == $c, $a == ($b == $c), ($a < $b) <=> $c, ($a <=> $b) == $c)));
d(fn() => assert(false && g($a . $b + $c, ($a . $b) + $c, $a << $b . $c, $a & $b == $c)));
d(fn() => assert(false && g(($a || $b) && $c, $a || $b && $c, ($a xor $b) || $c, $a xor ($b xor $c))));
d(fn() => assert(false && g(($a ?? $b) ?? $c, $a ?? ($b ?? $c), $a || $b ?? $c, ($a ?? $b) || $c)));
d(fn() => assert(false && g($a | $b ^ $c & $d, ($a | $b) ^ $c, $a % $b / $c * $d, $a >> ($b >> $c))));
// instanceof, whose operand PHP never puts in parentheses.
d(fn() => assert(false && g($a instanceof A, ($a + $b) instanceof B, $a instanceof B || $c, !$a instanceof C)));
d(fn() => assert(false && g($a instanceof $b, $a instanceof \A\B, ($a ? $b : $c) instanceof D)));
// Unary operators and casts.
d(fn() => assert(false && g(!$a, -$a, +$a, ~$a, @$a, !!$a, - -$a, !-$a, -(int)$a, @f())));
d(fn() => assert(false && g(!($a + $b), -($a ** $b), (int)($a . $b), (string) $a, (bool)$a, (float)$a)));
d(fn() => assert(false && g((array)$a, (object)$a, (!$a) + $b, $c * (-$a), (-$a) ** 2, !($a++))));
d(fn() => assert(false && g($a++, ++$a, $a--, --$a, $a->b++, ++$a[0], -++$a)));
// Ternaries, coalescing and assignments.
d(fn() => assert(false && g($a ? $b : $c, $a ?: $b, ($a ? $b : $c) ? $d : $e, $a ? $b : ($c ? $d : $e))));
d(fn() => assert(false && g(($a ?: $b) ?: $c, $a ?: ($b ?: $c), ($a ? $b : $c) + 1, $a ?? $b ?: $c)));
d(fn() => assert(false && g($x = $a, $x += 1, $x .= "s", $x ??= 1, $x = &$a, $x = $y = $z, ($x = 1) && $y)));
d(fn() => assert(false && g($x -= 1, $x *= 1, $x /= 1, $x %= 1, $x **= 1, $x &= 1, $x |= 1, $x ^= 1)));
d(fn() => assert(false && g($x <<= 1, $x >>= 1, $a[] = 1, $a->b = 1, A::$b = 1, $x = &f(), $a xor $x = 1)));
d(fn() => assert(false && g([$a, $b] = $c, list($a) = $b, [, $a] = $b, ['k' => $a] = $b, [[$a], $b] = $c)));
// Literals: numbers as PHP reads them, floats as echo writes them, strings as PHP quotes them.
d(fn() => assert(false && g(1, 0x1F, 0b11, 017, 0o17, 1_000, 9223372036854775807, 9223372036854775808)));
d(fn() => assert(false && g(1.5, 1., .5, 1e3, 1E-3, 1.0e100, 0.1, 0.30000000000000004, -0.0, 1e14, 1e15)));
d(fn() => assert(false && g(1.23456789012345678, 100000.0, 123456789012345.0, 1e999, -1e999, 0.1e-5)));
d(fn() => assert(false && g('a', "b", 'it\'s', "a'b", 'a"b', "a\"b", 'a\\b', "a\\b", '', "", 'a$', "{")));
d(fn() => assert(false && g("a\nb", "\t", "\r\v\f\e", "\x00", "\x1f", "a\x7fb", "\x80\xff", 'a\nb', "\x01\\\$\"")));
d(fn() => assert(false && g("a" . "b", "a" . 1, 1 . 2, 1.5 . "x", "a" . "b" . $c, $c . "a" . "b")));
d(fn() => assert(false && g(<<<E
    heredoc
      kept
    E, <<<'E'
    nowdoc $a
    E)));
// Strings with variables in them.
d(fn() => assert(false && g("$a", "$a$b", "{$a}b", "{$a} b", "{$a}_", "{$a}[", "{$a}->b", "{$a}1", "{$a}é")));
d(fn() => assert(false && g("$a[1]", "$a[k]", "$a[$b]", "$a[-1]", "$a->b", "{$a->b->c}", "{$a[1][2]}")));
d(fn() => assert(false && g("{$a()}", "{$a::$b}", "x{$a}y\n\"$", "\\$a", "$a\n", "$a\$", "a\x01$a", <<<E
    in $a heredoc
    E)));
// Arrays.
d(fn() => assert(false && g([], [1], [1, 2,], ['a' => 1, 2 => [3]], array(), array(1 => 2), [&$a], [1 => &$a])));
// Constants and names, as written.
d(fn() => assert(false && g(true, TRUE, True, false, null, NULL, \null, \True, PHP_EOL, \PHP_EOL, M_PI)));
d(fn() => assert(false && g(E_ALL, INF, PHP_INT_MAX + 1, PHP_INT_MIN, FOO, \FOO, A\FOO, namespace\FOO)));
d(fn() => assert(false && g(__LINE__, __FILE__ === "", __DIR__ === "", __FUNCTION__, __CLASS__, __METHOD__)));
d(fn() => assert(false && g(__NAMESPACE__, __TRAIT__)));
// Variables, elements, members and calls.
d(fn() => assert(false && g($a, $$a, ${$a}, $$a[0], $a[0], $a[0][1], $a["k"], $a[$b], "s"[0], [1][0])));
d(fn() => assert(false && g(A::B[0], C[0], $a->b, $a->$b, $a->{$b}, $a->{"b"}, $a?->b->c, $a::B)));
d(fn() => assert(false && g($a->b(), $a?->b(1), $a::b(), $a::$b, A::b(), A::$b, A::B, A::class, $a::class)));
d(fn() => assert(false && g(A::{$b}(), \A\B::c(), A\B::C, namespace\A::c(), SELF::B, Parent::b(), STATIC::b())));
d(fn() => assert(false && g(f(), f(1, 2), \f(), A\f(), namespace\f(), f(...), $a(...), $a->b(...), A::b(...))));
d(fn() => assert(false && g(f(...$a), f(a: 1), f(1, b: $c), $a(), $a()(), ($a)(), $a[0](), $a->b()(), f()[0])));
d(fn() => assert(false && g(f()->a, (new A)->b, (new A)[0], (new A)::B, new A, new A(1), new \A, new A\B)));
d(fn() => assert(false && g(new $a, new $a->b, new static, new self, new Self, new A + 1, new A instanceof B)));
// The base of an element is put in parentheses where it is an operation; of a member, never.
d(fn() => assert(false && g(($a + $b)[0], ($a ?? $b)[0], (-$a)[0], ($a = $b)[0], ($a ** $b)[0], ($a++)[0])));
d(fn() => assert(false && g(($a + $b)->c, ($a ?? $b)->c(), (-$a)::C, ($a = $b)::$s, ($a . "x")(), ("a" . "b")[0])));
// isset() of several, as PHP joins them; empty(); exit.
d(fn() => assert(false && g(isset($a), isset($a, $b[0]), isset($a->b, $c), !isset($a, $b), isset($a, $b) + 1)));
d(fn() => assert(false && g(empty($a), empty($a[0]), isset($a) . 1, exit, exit(1), die, die("x"))));
// Inside a function and a namespaced name, and an assertion that holds an assertion.
function fun() { assert(false && g(__FUNCTION__, [1, 'a' => $x ?? 2])); }
d(fn() => fun());
d(fn() => assert(assert(false, "inner")));
d(fn() => assert(false && assert($a > 1)));
d(fn() => assert(
    false
    &&
    g(
        1,
        2,
    )
));
echo "end\n";
