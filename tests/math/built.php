<?php
// The math functions whp's built-ins already hold, over edge and drawn inputs, every answer
// written by var_export, whose digits read back to the same float. whp/src/math/census.rs runs it
// on whp against built.out, PHP's own output, which inner-warren's docs/plans/whp/math.nu writes.

// A xorshift generator in ints, so the drawn inputs are the same wherever the page runs.
$state = 88172645463325252;
function next_bits() {
    global $state;
    $state ^= $state << 13;
    $state ^= ($state >> 7) & 0x01FFFFFFFFFFFFFF;
    $state ^= $state << 17;
    return $state;
}

/// A float with a random sign, a binary exponent in [lo, hi] and a random mantissa.
function drawn($lo, $hi) {
    $m = next_bits() & 0xFFFFFFFFFFFFF;
    $e = $lo + (next_bits() & 0x7FFFFFFF) % ($hi - $lo + 1);
    $x = (1 + $m / 4503599627370496) * 2.0 ** $e;
    return (next_bits() & 1) ? -$x : $x;
}

function show($f, $args, $r) {
    $parts = [];
    foreach ($args as $a) $parts[] = var_export($a, true);
    echo $f, '(', implode(', ', $parts), ') = ', var_export($r, true), "\n";
}

function threw($f, $e) {
    echo $f, ' threw ', get_class($e), ': ', $e->getMessage(), "\n";
}

function one($f, $x) {
    try {
        show($f, [$x], match ($f) {
            'abs' => abs($x),
            'ceil' => ceil($x),
            'floor' => floor($x),
            'sqrt' => sqrt($x),
            'is_finite' => is_finite($x),
        });
    } catch (Throwable $e) {
        threw($f, $e);
    }
}

function two($f, $x, $y) {
    try {
        show($f, [$x, $y], match ($f) {
            'fmod' => fmod($x, $y),
            'fdiv' => fdiv($x, $y),
            'intdiv' => intdiv($x, $y),
        });
    } catch (Throwable $e) {
        threw($f, $e);
    }
}

$EDGES = [
    0.0, -0.0, 5.0E-324, -5.0E-324, 2.225073858507201E-308, PHP_FLOAT_MIN, PHP_FLOAT_MAX,
    -PHP_FLOAT_MAX, INF, -INF, NAN, 1.0, -1.0, 0.5, -0.5, 1.5, -1.5, 2.5, -2.5, 0.49999999999999994,
    -0.49999999999999994, 3.0, 10.0, 0.1, 1.0E-300, 1.0E300, 4503599627370495.5, 4503599627370497.0,
    9007199254740992.0, 9007199254740993.0, 9.2233720368547758E18, -9.2233720368547758E18,
    1.8446744073709552E19, M_PI, -M_PI, 2.718281828459045, 1.0000000000000002, 0.9999999999999999,
];
$INTS = [0, 1, -1, 2, -2, 3, 7, -7, 10, 1000, 9007199254740993, -9007199254740993, PHP_INT_MAX,
    PHP_INT_MIN, PHP_INT_MIN + 1, PHP_INT_MAX - 1];

$xs = $EDGES;
for ($i = 0; $i < 300; $i++) $xs[] = drawn(-30, 60);
for ($i = 0; $i < 100; $i++) $xs[] = drawn(-1074, 1023);

foreach (['abs', 'ceil', 'floor', 'sqrt', 'is_finite'] as $f) {
    foreach ($xs as $x) one($f, $x);
    foreach ($INTS as $n) one($f, $n);
}
show('pi', [], pi());

$ys = [0.0, -0.0, 5.0E-324, 1.0, -1.0, 0.5, 2.0, 3.0, -3.0, 0.1, 10.0, 1.0E300, -1.0E-300, INF, -INF, NAN, M_PI];
foreach (['fmod', 'fdiv'] as $f) {
    foreach ($EDGES as $x) foreach ($ys as $y) two($f, $x, $y);
    for ($i = 0; $i < 300; $i++) two($f, drawn(-30, 60), drawn(-30, 30));
    for ($i = 0; $i < 100; $i++) two($f, drawn(-1074, 1023), drawn(-1074, 1023));
    foreach ($INTS as $p) foreach ($INTS as $q) two($f, $p, $q);
}
foreach ($INTS as $p) foreach ($INTS as $q) two('intdiv', $p, $q);
for ($i = 0; $i < 200; $i++) two('intdiv', next_bits(), next_bits() >> (next_bits() & 63));

echo "end\n";
