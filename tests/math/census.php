<?php
// PHP's math functions over edge and drawn inputs, one call a line, every float written as the
// hex of its bits (pack 'E'), for whp/src/math/census.rs. Rerun on the oracle by inner-warren's
// docs/plans/whp/math.nu.
//
// A line: the function, its arguments, its answer, then a note for each deprecation it raised.
// A float is 16 hex digits, an int `i` and its digits, a string `s` and the hex of its bytes,
// a bool `b0` or `b1`, a throwable `T`, its class, `:` and the hex of its message. A note is `d`
// and the hex of its message.

mt_srand(20261126);

$notes = [];
set_error_handler(function (int $no, string $text) use (&$notes) {
    $notes[] = 'd' . bin2hex($text);
    return true;
});

function enc(mixed $v): string {
    return match (true) {
        is_float($v) => bin2hex(pack('E', $v)),
        is_int($v) => 'i' . $v,
        is_string($v) => 's' . bin2hex($v),
        is_bool($v) => $v ? 'b1' : 'b0',
    };
}

function call(string $f, mixed ...$args): void {
    global $notes;
    $notes = [];
    try {
        $r = enc($f(...$args));
    } catch (Throwable $e) {
        $r = 'T' . get_class($e) . ':' . bin2hex($e->getMessage());
    }
    echo $f, ' ', implode(' ', array_map('enc', $args)), ' ', $r;
    foreach ($notes as $n) echo ' ', $n;
    echo "\n";
}

function bits(float $x): int { return unpack('J', pack('E', $x))[1]; }
function unbits(int $b): float { return unpack('E', pack('J', $b))[1]; }

/// The float k steps along the bit patterns from x.
function step(float $x, int $k): float { return unbits(bits($x) + $k); }

/// x and its neighbours either side.
function around(float ...$xs): array {
    $out = [];
    foreach ($xs as $x) { $out[] = step($x, -1); $out[] = $x; $out[] = step($x, 1); }
    return $out;
}

/// n floats: random sign (or positive), a binary exponent drawn in [lo, hi], a random mantissa.
function draw(int $n, int $lo, int $hi, bool $signed = true): array {
    $out = [];
    for ($i = 0; $i < $n; $i++) {
        $m = (mt_rand(0, 0xFFFFF) << 32) | (mt_rand(0, 0xFFFF) << 16) | mt_rand(0, 0xFFFF);
        $e = mt_rand($lo, $hi) + 1023;
        $s = ($signed && mt_rand(0, 1)) ? PHP_INT_MIN : 0;
        if ($e < 1) {
            // Below the normal range: a subnormal, its mantissa shifted down.
            $m = ((1 << 52) | $m) >> (1 - $e);
            $e = 0;
        }
        $out[] = unbits($s | ($e << 52) | $m);
    }
    return $out;
}

/// n floats of uniformly random bits, any NAN among them.
function any_bits(int $n): array {
    $out = [];
    for ($i = 0; $i < $n; $i++) {
        $out[] = unbits((mt_rand(0, 0xFFFF) << 48) | (mt_rand(0, 0xFFFF) << 32) | (mt_rand(0, 0xFFFF) << 16) | mt_rand(0, 0xFFFF));
    }
    return $out;
}

$EDGES = [
    0.0, -0.0, 5e-324, -5e-324, 2.225073858507201e-308, -2.225073858507201e-308,
    PHP_FLOAT_MIN, -PHP_FLOAT_MIN, PHP_FLOAT_MAX, -PHP_FLOAT_MAX, INF, -INF, NAN, -NAN,
    1.0, -1.0, 0.5, -0.5, 2.0, -2.0, 3.0, 10.0, 0.1, -0.1, 0.7, 100.0, 1e-8, 1e-16, 1e-300, 1e300,
    1e22, 1e308, M_PI, -M_PI, M_PI_2, -M_PI_2, M_PI_4, 2 * M_PI, M_E, M_LN2, M_SQRT2,
    9007199254740992.0, 9007199254740994.0, (float) PHP_INT_MAX, (float) PHP_INT_MIN,
    18446744073709551616.0, 1.7976931348623157e308 / 2, 4.4942328371557893e307,
    1 + PHP_FLOAT_EPSILON, 1 - PHP_FLOAT_EPSILON / 2, -(1 + PHP_FLOAT_EPSILON), -(1 - PHP_FLOAT_EPSILON / 2),
];

/// Each function's own edges beside the common ones.
$OWN = [
    'sin' => [...around(M_PI, 2 * M_PI, 1e22, 6.0e9, 8.98846567431158e307), 1e10 * M_PI],
    'cos' => [...around(M_PI_2, 3 * M_PI_2, 1e22, 1.5e300), 1e6 * M_PI],
    'tan' => [...around(M_PI_2, -M_PI_2, 3 * M_PI_2, 1e22, 0.7853981633974483)],
    'asin' => around(1.0, -1.0, 0.5, 1e-8),
    'acos' => around(1.0, -1.0, 0.5, -0.5, 1e-8),
    'atan' => around(1e16, -1e16, 1.0, 1e-8, 2.0),
    'sinh' => around(710.4758600739439, -710.4758600739439, 22.0, 1e-8, 0.5),
    'cosh' => around(710.4758600739439, -710.4758600739439, 22.0, 1e-8, 0.5),
    'tanh' => around(22.0, -22.0, 19.06154746539849, 1e-8, 0.5, 1.0),
    'asinh' => around(2.0, 0.5, 268435456.0, 3.725290298461914e-9, 1e-8, -2.0),
    'acosh' => around(1.0, 2.0, 268435456.0, 1.5, 1e300),
    'atanh' => around(1.0, -1.0, 0.5, -0.5, 3.725290298461914e-9, 1e-8),
    'exp' => around(709.782712893384, -745.1332191019411, -708.3964185322641, 1e-8, 1.0, -1.0),
    'expm1' => around(709.782712893384, -37.42994775023705, 0.34657359027997264, -0.34657359027997264, 1e-8, 1e-17),
    'log' => around(1.0, 2.0, M_E, 0.5, 1e-300, 5e-324),
    'log10' => around(1.0, 10.0, 100.0, 1e22, 0.1, 5e-324),
    'log1p' => around(-1.0, 1e-8, -0.5, 0.41421356237309503, -0.2928932188134524, 1e-17),
    'deg2rad' => around(180.0, 90.0, 360.0, 1e300, 1.0),
    'rad2deg' => around(M_PI, M_PI_2, 1e300, 1e306, 1.0),
    'is_nan' => [],
    'is_infinite' => [],
];

/// The drawn inputs each function takes: [count, lo, hi, signed] by binary exponent.
$DRAWN = [
    'sin' => [[150, -30, 30, true], [200, -2, 3, true], [50, 30, 1023, true]],
    'cos' => [[150, -30, 30, true], [200, -2, 3, true], [50, 30, 1023, true]],
    'tan' => [[150, -30, 30, true], [200, -2, 3, true], [50, 30, 1023, true]],
    'asin' => [[300, -60, -1, true], [100, -1074, -1, true]],
    'acos' => [[300, -60, -1, true], [100, -1074, -1, true]],
    'atan' => [[300, -30, 60, true], [100, -1074, 1023, true]],
    'sinh' => [[300, -30, 9, true], [100, -60, 10, true]],
    'cosh' => [[300, -30, 9, true], [100, -60, 10, true]],
    'tanh' => [[300, -30, 5, true], [100, -60, 10, true]],
    'asinh' => [[300, -30, 60, true], [100, -1074, 1023, true]],
    'acosh' => [[300, 0, 60, false], [100, 0, 1023, false]],
    'atanh' => [[300, -60, -1, true], [100, -1074, -1, true]],
    'exp' => [[300, -30, 9, true], [100, -60, 10, true]],
    'expm1' => [[300, -30, 9, true], [100, -60, 10, true]],
    'log' => [[200, -1074, 1023, false], [200, -2, 2, false]],
    'log10' => [[200, -1074, 1023, false], [200, -2, 2, false]],
    'log1p' => [[200, -60, 1023, false], [200, -60, -1, true]],
    'deg2rad' => [[400, -1074, 1023, true]],
    'rad2deg' => [[400, -1074, 1023, true]],
    'is_nan' => [],
    'is_infinite' => [],
];

foreach ($OWN as $f => $own) {
    $xs = [...$EDGES, ...$own];
    foreach ($DRAWN[$f] as [$n, $lo, $hi, $signed]) $xs = [...$xs, ...draw($n, $lo, $hi, $signed)];
    $xs = [...$xs, ...any_bits(50)];
    foreach ($xs as $x) call($f, $x);
}

// Two floats: the common edges paired, then drawn pairs.
$PAIRED = [
    0.0, -0.0, 5e-324, -5e-324, PHP_FLOAT_MIN, PHP_FLOAT_MAX, -PHP_FLOAT_MAX, INF, -INF, NAN,
    1.0, -1.0, 0.5, -0.5, 2.0, -2.0, 3.0, 10.0, 0.1, M_E, 1e300, -1e-300,
    9007199254740992.0, (float) PHP_INT_MAX, 1 + PHP_FLOAT_EPSILON, 1 - PHP_FLOAT_EPSILON / 2,
];
$PAIRS = [
    'atan2' => [[[300, -30, 30, true], [300, -30, 30, true]], [[100, -1074, 1023, true], [100, -1074, 1023, true]]],
    'hypot' => [[[300, -30, 30, true], [300, -30, 30, true]], [[200, -1074, 1023, true], [200, -1074, 1023, true]]],
    'fpow' => [[[300, -10, 10, false], [300, -10, 6, true]], [[100, -10, 10, true], [100, -1074, 1023, true]]],
    'pow' => [[[300, -10, 10, false], [300, -10, 6, true]], [[100, -10, 10, true], [100, -1074, 1023, true]]],
    'log' => [[[300, -1074, 1023, false], [300, -10, 10, false]], [[100, -1074, 1023, true], [100, -1074, 1023, true]]],
];
foreach ($PAIRS as $f => $draws) {
    foreach ($PAIRED as $x) foreach ($PAIRED as $y) call($f, $x, $y);
    foreach ($draws as [[$n, $lo, $hi, $s], [$m, $lo2, $hi2, $s2]]) {
        $xs = draw($n, $lo, $hi, $s);
        $ys = draw($m, $lo2, $hi2, $s2);
        foreach ($xs as $i => $x) call($f, $x, $ys[$i]);
    }
}
// Powers at whole exponents, where the answer is often exact; logarithms at the usual bases.
foreach (draw(150, -20, 20, true) as $x) call('fpow', $x, (float) mt_rand(-40, 40));
foreach (draw(150, -20, 20, true) as $x) call('pow', $x, (float) mt_rand(-40, 40));
foreach ([2.0, 10.0, M_E, 0.5, 3.0, 16.0, 8.0, 1e-300] as $base) {
    foreach ([...around(1.0, 2.0, 8.0, 10.0, 1000.0, 1024.0, 1e22, 0.001), ...draw(60, -1074, 1023, false)] as $x) call('log', $x, $base);
}

// pow over ints, and ints with floats.
$INTS = [0, 1, -1, 2, -2, 3, -3, 7, 10, -10, 1000, 3037000499, 3037000500, -3037000500, PHP_INT_MAX, PHP_INT_MIN];
foreach ($INTS as $p) foreach ([0, 1, 2, 3, -1, -2, 5, 20, 39, 62, 63, 64, 100, PHP_INT_MAX, PHP_INT_MIN] as $q) call('pow', $p, $q);
for ($i = 0; $i < 300; $i++) call('pow', mt_rand(-40, 40), mt_rand(-3, 70));
foreach ([0, 2, -2, PHP_INT_MAX] as $p) foreach ([0.0, -0.0, 0.5, -1.0, 2.0, 63.0, NAN, INF, -INF] as $q) { call('pow', $p, $q); call('pow', $q, $p); }

// The bases: strings of digits with prefixes, signs, spaces and invalid characters among them.
function digits_of(int $base): string { return substr('0123456789abcdefghijklmnopqrstuvwxyz', 0, $base); }

/// A random string mostly of the base's digits, any case, an invalid character now and then, and
/// sometimes a prefix.
function digit_string(int $base, int $len, int $junk): string {
    $d = digits_of($base);
    $s = '';
    for ($i = 0; $i < $len; $i++) {
        if ($junk && mt_rand(0, $junk) == 0) {
            $s .= ' -+.xobXOBz_!#'[mt_rand(0, 13)];
        } else {
            $c = $d[mt_rand(0, $base - 1)];
            $s .= mt_rand(0, 3) == 0 ? strtoupper($c) : $c;
        }
    }
    return $s;
}

$FIXED = [
    'bindec' => ['', '0', '1', '0b1', '0B1', 'b1', '00b1', '1b1', '0b', 'ob1', '112', ' 1', '1 ', '-1', '+1', '1.1',
        str_repeat('1', 63), str_repeat('1', 64), '1' . str_repeat('0', 63), '1' . str_repeat('0', 62),
        str_repeat('1', 65), str_repeat('1', 200), str_repeat('1', 1100), '0x1', "1\x001", ' 0b1', "\t1", "\n1", "1\n", "\r\v\f1", "\x001", '1 1', ' 0b1 ', '  ', "1\t\t", ' 1 1 ', ' b1', '0 b1'],
    'hexdec' => ['', '0', 'f', 'F', '0x1A', '0X1a', 'x1A', '00x1', '1x1', '0x', 'fg', ' f', '-f', 'ff.f',
        '7fffffffffffffff', '8000000000000000', 'ffffffffffffffff', '10000000000000000', '1fffffffffffff',
        '20000000000001', 'fffffffffffffffffffff', str_repeat('f', 300), '0b1', '0o7', "f\xfff", ' 0x1A', "0x1A\n", ' x1', '0 x1', 'f f'],
    'octdec' => ['', '0', '7', '8', '0o17', '0O17', 'o17', '00o7', '1o1', '0o', '017', '789', '-7',
        '777777777777777777777', '1000000000000000000000', '1777777777777777777777', '2000000000000000000000',
        str_repeat('7', 400), '0x7', '0b1'],
];
foreach ($FIXED as $f => $xs) foreach ($xs as $x) call($f, $x);
foreach (['bindec' => 2, 'hexdec' => 16, 'octdec' => 8] as $f => $base) {
    for ($i = 0; $i < 250; $i++) call($f, digit_string($base, mt_rand(1, 90), mt_rand(0, 1) ? 0 : 12));
}

$DEC = [0, 1, -1, 2, 7, 8, 15, 16, 255, 256, PHP_INT_MAX, PHP_INT_MIN, PHP_INT_MIN + 1, -256];
for ($i = 0; $i < 60; $i++) $DEC[] = (mt_rand(0, 0xFFFF) << 48) | (mt_rand(0, 0xFFFF) << 32) | (mt_rand(0, 0xFFFF) << 16) | mt_rand(0, 0xFFFF);
for ($i = 0; $i < 30; $i++) $DEC[] = mt_rand(-100000, 100000);
foreach (['decbin', 'dechex', 'decoct'] as $f) foreach ($DEC as $n) call($f, $n);

foreach (['ff', 'FF', '0', '', ' ff ', "\tff", ' 0xff', '0xff', 'z', 'Z', '-ff', 'f.f', '0x1f', '0b101', '0o17', str_repeat('f', 20), str_repeat('z', 40)] as $s) {
    foreach ([[16, 2], [16, 10], [16, 36], [36, 16], [36, 2], [2, 36], [10, 10], [8, 16]] as [$from, $to]) call('base_convert', $s, $from, $to);
}
foreach ([str_repeat('f', 255), str_repeat('f', 256), str_repeat('f', 300), str_repeat('f', 300) . 'g', 'g' . str_repeat('f', 300), '1' . str_repeat('0', 1023), str_repeat('1', 1024), str_repeat('1', 1025), str_repeat('z', 198), str_repeat('z', 199)] as $s) {
    foreach ([[16, 10], [16, 2], [16, 36], [2, 2], [2, 3], [36, 2], [36, 36]] as [$from, $to]) call('base_convert', $s, $from, $to);
}
foreach ([[1, 10], [0, 10], [37, 10], [-1, 10], [10, 1], [10, 37], [1, 37], [37, 1], [PHP_INT_MAX, 10], [10, PHP_INT_MIN]] as [$from, $to]) call('base_convert', '11', $from, $to);
for ($i = 0; $i < 400; $i++) {
    $from = mt_rand(2, 36);
    $to = mt_rand(2, 36);
    $len = mt_rand(0, 3) == 0 ? mt_rand(14, 60) : mt_rand(1, 13);
    call('base_convert', digit_string($from, $len, mt_rand(0, 2) ? 0 : 15), $from, $to);
}

echo "end\n";
