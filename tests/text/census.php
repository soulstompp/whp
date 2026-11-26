<?php
// The census of the functions that format and parse text: every case with PHP's own answer,
// written for whp/src/text/census.rs to compare. Rerun by inner-warren's docs/plans/whp/text.nu.
//
// Each case is one line, its answer the next, starting "= ". Bytes are written in hex after x.
//
// fmt <s|v|f> x<format> <args>        sprintf, vsprintf or fprintf (to a memory stream)
// scan x<string> x<format> <vars>     sscanf; vars -1 returns the array, else that many variables
// csv x<string> x<sep> x<enc> x<esc>  str_getcsv
// put x<sep> x<enc> x<esc> x<eol> <args>   fputcsv's line (to a memory stream)
// vc x<a> x<b>, vco x<a> x<b> x<op>   version_compare, its two forms
// nat x<a> x<b>                       strnatcmp and strnatcasecmp
// b64e x<s>, b64d x<s>, bin2hex x<s>, hex2bin x<s>, rot13 x<s>
//
// An argument is n, t, f, i<int>, d<the double's bits>, s<hex>, or A0 or A1 (an empty or a
// non-empty array). An answer is text x<hex>, throw <class> x<message>, warn <level> x<message>
// (the first warning, notice or deprecation raised; whatever the call gave after it is not
// kept), null, array <values>, count <n> <values> (u where a variable was left as it was),
// fields <values>, int <n>, bool t|f, cmp <n> <n>, false, or two answers joined by " | " where a
// case has two.

mt_srand(20261126);

$warn = null;
set_error_handler(function (int $no, string $str) use (&$warn) {
    if ($warn === null) $warn = [$no, $str];
    return true;
});

$cases = 0;

function h(string $s): string { return 'x' . bin2hex($s); }

function tok(mixed $v): string {
    if ($v === null) return 'n';
    if ($v === true) return 't';
    if ($v === false) return 'f';
    if (is_int($v)) return 'i' . $v;
    if (is_float($v)) return 'd' . bin2hex(pack('E', $v));
    if (is_string($v)) return 's' . bin2hex($v);
    if (is_array($v)) return $v === [] ? 'A0' : 'A1';
    throw new Exception('a value the census cannot write');
}

function toks(array $vs): string { return implode(' ', array_map('tok', $vs)); }

function pick(array $a): mixed { return $a[mt_rand(0, count($a) - 1)]; }

/** One call: its answer, the first warning it raised taking the place of what it gave. */
function answer(callable $f): string {
    global $warn;
    $warn = null;
    try {
        $r = $f();
        if ($warn !== null) return 'warn ' . $warn[0] . ' ' . h($warn[1]);
        return $r;
    } catch (Throwable $e) {
        if ($warn !== null) return 'warn ' . $warn[0] . ' ' . h($warn[1]);
        return 'throw ' . get_class($e) . ' ' . h($e->getMessage());
    }
}

function emit(string $case, string $answer): void {
    global $cases;
    $cases++;
    echo $case, "\n= ", $answer, "\n";
}

// ---- the printf family ----

function fmt(string $mode, string $format, array $args): void {
    $a = answer(function () use ($mode, $format, $args) {
        if ($mode === 's') return 'text ' . h(sprintf($format, ...$args));
        if ($mode === 'v') return 'text ' . h(vsprintf($format, $args));
        $m = fopen('php://memory', 'w+');
        $n = fprintf($m, $format, ...$args);
        rewind($m);
        $t = stream_get_contents($m);
        if ($n !== strlen($t)) throw new Exception('fprintf counted otherwise');
        return 'text ' . h($t);
    });
    emit("fmt $mode " . h($format) . ($args ? ' ' . toks($args) : ''), $a);
}

function random_double(): float {
    do {
        $x = unpack('E', pack('NN', mt_rand(0, 0x7fffffff) | (mt_rand(0, 1) << 31), mt_rand(0, 0x7fffffff) | (mt_rand(0, 1) << 31)))[1];
    } while (is_nan($x));
    return $x;
}

$ints = [0, 1, -1, 5, -5, 7, 42, -42, 65, 255, 256 + 65, 1000, 123456789, -123456789, 2147483647,
    2147483648, PHP_INT_MAX, PHP_INT_MIN, PHP_INT_MIN + 1, 4294967296, 0x7fffffff00000000];
$floats = [0.0, -0.0, 0.5, -0.5, 1.5, 2.5, -2.5, 3.5, 0.05, 0.15, 0.25, 0.1, 0.2, 0.3, 1 / 3,
    2 / 3, 1.005, 9.9995, 9.9996, 99.5, 999999.5, 9999995.0, 0.0001, 0.00001, 0.0001234567,
    1.2345e-5, 123456.789, 1234567.0, 1e14, 1e15, 1e16, 1e17, 1e20, 1e22, 1e100, 1e300,
    1.7976931348623157e308, 2.2250738585072014e-308, 5e-324, 1e-300, -1e-300, -1e20, 1e-10,
    0.1 + 0.2, 123456789012345678.0, 9007199254740993.0, 4.35, 0.035, 1.45, 8.875,
    9.2233720368547758e18, -9.2233720368547758e18, 9.2233720368547748e18, -9.3e18, 1.9, -1.9,
    NAN, INF, -INF];
$strings = ['', 'a', 'abc', 'abcdef', '12', '-12', '12abc', ' 12', '12 ', "\n12", '+5',
    '-3.5e2', '1e3', '1.5', '.5', '5.', '0x1A', '0b11', '012', '1e400', '-1e400', 'INF', 'NAN',
    '9999999999999999999', '-9999999999999999999', '9223372036854775808', '1_000', 'abc def',
    "\0", "a\0b", "\u{e9}", "\u{e9}t\u{e9}", "\xff\xfe", 'A', ' ', '1e', '1e+', '-', '-0',
    '0.0', '-0.0', '1.0E+25', '   -7.25xyz', "\t\v\f\r 3"];
$others = [null, true, false, [], [1]];

function a_value(): mixed {
    global $ints, $floats, $strings, $others;
    $r = mt_rand(0, 99);
    if ($r < 25) return pick($ints);
    if ($r < 35) return mt_rand(-100000, 100000);
    if ($r < 60) return pick($floats);
    if ($r < 72) return random_double();
    if ($r < 76) return mt_rand(-1000000, 1000000) / pick([10, 100, 1000, 8, 16, 1024]);
    if ($r < 94) return pick($strings);
    return pick($others);
}

$convs = str_split('bcdeEfFgGhHosuxX');
$flagsets = ['', '-', '+', ' ', '0', '-0', '+0', '-+', '-+0', '0-', "'x", "-'x", "+'x", "'0",
    "-'0", "+'0", "'*", "'x0", "0'x", "' ", "'-", "''", "'\u{0}", '00', '--', '++', "-'x+0"];
$widths = ['', '', '', '0', '1', '2', '5', '8', '12', '20', '30', '60'];
$precisions = ['', '', '', '.', '.0', '.1', '.2', '.3', '.6', '.10', '.14', '.15', '.16',
    '.17', '.20', '.40', '.53', '.54', '.60'];

// Every conversion with every flag set, at a width and on values of every kind.
foreach ($convs as $c) {
    foreach ($flagsets as $fl) {
        foreach (['', '10', '25'] as $w) {
            foreach ([5, -5, 0, 5.5, -5.5, 0.0, -0.0, 'ab', 1e-10, -1e20] as $v) {
                fmt('s', "[%{$fl}{$w}{$c}]", [$v]);
            }
            fmt('s', "[%{$fl}{$w}.2{$c}]", [-5.5]);
            fmt('s', "[%{$fl}{$w}.0{$c}]", [255]);
            foreach ([NAN, INF, -INF] as $v) fmt('s', "[%{$fl}{$w}{$c}]", [$v]);
        }
    }
}

// Every conversion at every precision on the pools.
foreach ($convs as $c) {
    foreach ($precisions as $p) {
        foreach (array_merge($ints, $floats) as $v) fmt('s', "%{$p}{$c}", [$v]);
        foreach ($strings as $v) fmt('s', "%{$p}{$c}", [$v]);
        foreach ($others as $v) fmt('s', "%{$p}{$c}", [$v]);
    }
}

// Drawn formats: one to three conversions among text, some by position, some with * forms.
for ($i = 0; $i < 30000; $i++) {
    $n = mt_rand(1, 3);
    $format = pick(['', 'a', '<', '%%', ' ']);
    $args = [];
    $positional = mt_rand(0, 4) === 0;
    for ($k = 0; $k < $n; $k++) {
        $spec = '%';
        if ($positional) $spec .= mt_rand(1, $n + (mt_rand(0, 9) === 0 ? 1 : 0)) . '$';
        $spec .= pick($flagsets);
        if (mt_rand(0, 11) === 0) {
            $spec .= '*';
            if (!$positional) $args[] = pick([0, 1, 3, 8, 15, -1, '4', 2.0, null, true]);
        } else {
            $spec .= pick($widths);
        }
        if (mt_rand(0, 11) === 0) {
            $spec .= '.*';
            if (!$positional) $args[] = pick([0, 1, 2, 6, 17, -1, -2, 60, '3', 1.0, false]);
        } else {
            $spec .= pick($precisions);
        }
        $spec .= mt_rand(0, 60) === 0 ? pick(['y', 'l', 'ld', '#', '$', 'D', 'i', 'n', '']) : pick($convs);
        $format .= $spec . pick(['', '', 'b', ' | ', "\u{e9}", "\0"]);
        $args[] = a_value();
    }
    if ($positional) {
        $args = [];
        for ($k = 0; $k < $n; $k++) $args[] = mt_rand(0, 3) === 0 ? pick([0, 2, 7, -1]) : a_value();
    }
    if (mt_rand(0, 15) === 0) array_pop($args);
    if (mt_rand(0, 15) === 0) $args[] = a_value();
    if (str_contains($format, "*")) $args = array_map(fn($v) => is_int($v) && abs($v) > 100000 ? 7 : $v, $args);
    fmt(pick(['s', 's', 's', 's', 'v', 'f']), $format, $args);
}

// Formats PHP refuses, and how many arguments each needs.
$bad = ['%y', '%', '%0$d', "%'", '%5', '%*d', '%1$*d', '%*1$d', '%1$*2$d', '%.*2$f', '%1$.*f',
    '%-', 'a%%b', '%%%', '%2147483648$d', '%2147483647$d', '%2147483646$d', '%99999999999d',
    '%2147483647d', '%.99999999999f', '%.2147483647f', '%.2147483646s', '%1$y', '%5$y', '%y%d',
    '%d%y', '%l', '%ld', '%lld', '%ly', '%-5', "%'x", "%'x-5", '%5.', '%.5', '%1$1$d',
    '%*1$*2$d', '%.*.*d', '%**d', '%1$*1$d', '%hd', '%#x', '%5$s', '%s %s %3$s', '%3$s %s %s',
    '%1$s %s %s', '%d %1$d', '%1$d %d %d', '%*.*s', '%.*s', '%.*e', '%.*g', '%.*G', '%.*h',
    '%.*H', '%*s', '%2$*1$s', '%1$-*2$s|', "%1\$'x*2\$s", '%1$.*2$f', '%2$.*1$e', '%0$s',
    '%00$s', '%01$s', '%1$', '%1$*', '%*', '%.*', '%1$.', '%1$5', "%1\$'", "%1\$'x", '%%d',
    'abc', '', '%%', '%d', '%d%d%d', '%1$s%1$s', "%'\u{e9}5s", '%-%', '%+%', '%5%', "%'x%",
    '%.2%', '%1$%', '%F%f%e', '%c%c'];
$bad_args = [[], [1], [1, 2], [1, 2, 3], ['a', -3, 5.5], [3, 'abc'], [-2, 'abc'], [-1, 1.5],
    [2147483646, 'a'], ['abc', 3], [1.5, 2], [null, 'x'], [8, 2, 3.14159]];
foreach ($bad as $f) {
    foreach ($bad_args as $a) {
        if (str_contains($f, '*') && $a === [2147483646, 'a']) continue;
        foreach (['s', 'v', 'f'] as $m) fmt($m, $f, $a);
    }
}

// Widths and precisions taken from arguments, at their edges.
foreach ([0, 1, 5, 40, -1, -5, 2147483646 + 0 * 0, '5', 5.0, null, true, false, [], 'x'] as $w) {
    if ($w === 2147483646) continue;
    foreach (['d', 's', 'f', 'g', 'e', 'x', 'c'] as $c) {
        fmt('s', "%*$c|", [$w, 42]);
        fmt('s', "%-*$c|", [$w, -4.5]);
        fmt('s', "%.*$c|", [$w, 3.14159]);
        fmt('s', "%.*$c|", [$w, 'abcdef']);
        fmt('v', "%*.*$c|", [$w, $w, 1234.5678]);
        fmt('s', "%1\$*2\$$c|", [7, $w]);
        fmt('s', "%2\$.*1\$$c|", [$w, 0.5]);
    }
}

// Wide output.
foreach ([100, 1000, 10000, 100000] as $w) {
    fmt('s', "%{$w}d", [5]);
    fmt('s', "%-'#{$w}s|", ['x']);
    fmt('s', "%0{$w}.3f", [-1.5]);
    fmt('s', "%*s", [$w, 'y']);
}

// ---- sscanf ----

function scan(string $s, string $f, int $vars): void {
    $a = answer(function () use ($s, $f, $vars) {
        if ($vars < 0) {
            $r = sscanf($s, $f);
            if ($r === null) return 'null';
            if (!is_array($r)) return 'odd ' . tok($r);
            return trim('array ' . toks($r));
        }
        $vals = array_fill(0, $vars, 'unset-' . "\u{1}");
        $refs = [];
        foreach ($vals as $k => &$v) $refs[] = &$v;
        unset($v);
        $r = sscanf($s, $f, ...$refs);
        $out = [];
        foreach ($vals as $v) $out[] = $v === 'unset-' . "\u{1}" ? 'u' : tok($v);
        return trim('count ' . tok($r) . ' ' . implode(' ', $out));
    });
    emit('scan ' . h($s) . ' ' . h($f) . ' ' . $vars, $a);
}

/** How many variables a format assigns, as sscanf counts them, where it is plain. */
function scan_vars(string $f): int {
    preg_match_all('/%(\d+\$)?(\*)?\d*[hlL]?(\[\^?\]?[^\]]*\]|.)/s', $f, $m, PREG_SET_ORDER);
    $n = 0;
    $max = 0;
    foreach ($m as $x) {
        if ($x[3] === '%') continue;
        if ($x[2] === '*') continue;
        $n++;
        if ($x[1] !== '') $max = max($max, (int) $x[1]);
    }
    return max($n, $max);
}

$scan_fixed = [
    ["SN/2350001", "SN/%d"], ["January 01 2000", "%s %d %d"], ["24\tLewis Carroll", "%d\t%s %s"],
    ["", "%d"], ["", ""], ["abc", ""], ["abc", "abc"], ["abc", "abd"], ["12", "%d %d"],
    ["12 ", "%d %d"], ["12 x", "%d %d"], ["x", "%d"], ["  12", "%d"], ["-12", "%d"],
    ["+12", "%d"], ["- 12", "%d"], ["12abc", "%d%s"], ["99999999999999999999", "%d"],
    ["-99999999999999999999", "%d"], ["18446744073709551615", "%u"], ["18446744073709551616", "%u"],
    ["99999999999999999999", "%u"], ["-1", "%u"], ["-99999999999999999999", "%u"],
    ["0x1A", "%x"], ["1A", "%x"], ["ff", "%X"], ["0x", "%x"], ["777", "%o"], ["8", "%o"],
    ["0x1A 012 12 0b1", "%i %i %i %i"], ["12345", "%2d%3d"], ["abcdef", "%2s%3s"],
    ["abcdef", "%c%c"], ["abcdef", "%3c"], ["a b", "%c%c%c"], ["a b", "%c%c %c"],
    ["a\tb", "%c%c%c"], ["ab", "%c%c%c"], ["a", "%c%c"], ["abc", "%2c%2c"], [" a", "%c"],
    [" a", " %c"], ["1.5e3 2.5 .5 5. 1e", "%f %f %f %f %f"], ["1.5e3", "%e"], ["1.5e3", "%E"],
    ["1.5e3", "%g"], ["inf nan", "%f %f"], ["abc", "%n"], ["", "%n"], ["abc", "a%nb%nc%n"],
    ["abc def", "%s%n"], ["abc", "%[a-b]"], ["abc", "%[^c]"], ["a]b", "%[]a]"], ["a-b", "%[a-]"],
    ["abc", "%["], ["abc", "%[a"], ["abc", "%[]"], ["abc", "%[^]"], ["abc", "%*s"],
    ["abc def", "%*s %s"], ["abc def", "%2\$s %1\$s"], ["abc def", "%1\$s %s"],
    ["abc def", "%3\$s"], ["abc", "%y"], ["abc", "%"], ["abc", "%%"], ["%abc", "%%%s"],
    ["abc", "%ld"], ["abc", "%hs"], ["abc", "%Ls"], ["12", "%D"], ["12", "%b"], ["12", "%F"],
    ["12", "%G"], ["12", "%0d"], ["1 2 3", "%d %d"], ["1   2", "%d %d"], ["1\n2", "%d %d"],
    ["1,2", "%d,%d"], ["1, 2", "%d,%d"], ["1 ,2", "%d,%d"], ["ab", "a b"], ["a b", "ab"],
    ["a  b", "a b"], ["-0x1A", "%x"], ["0x1A", "%2x"], ["0x1A", "%3x"], ["abc", "%5[a-z]"],
    ["abc", "%2[a-z]"], ["123abc", "%[0-9]%[a-z]"], ["abc", "%[0-9]"], ["abc", "%[z-a]"],
    ["a^b", "%[^^]"], ["a-z", "%[-a]"], ["abc", "%*d%s"], ["12 abc", "%*d %n%s"],
    ["+-1.5e+3x", "%f%s"], ["1.5e+", "%f%s"], ["1.5e+x", "%f%s"], ["-.5", "%f"], [".", "%f"],
    ["-", "%d"], ["+", "%d%s"], ["1e5", "%d%s"], ["12.5", "%d%s"], ["12345", "%3f%s"],
    ["123", "%1d%1d%1d%1d"], ["1 2", "%d%d"], ["12", "%2\$d"], ["12 34", "%2\$d %2\$d"],
    ["12", "%0\$d"], ["12", "%1\$*d"], ["12", "%*1\$d"], ["12 13", "%d%%%d"],
    ["12%13", "%d%%%d"], ["12 % 13", "%d %% %d"], ["12", "%d%"], ["xyz", "x%cz"],
    ["\0a", "%c%c"], ["a\0b", "%s%s"], ["ab", "a\0b%s"], ["abc", "%ls"], ["abc", "%hd"],
    ["1", "%5\$s %s"], ["a", "%1\$s%1\$s"], ["3 4", "%u %u"], ["-9223372036854775808", "%u"],
    ["9223372036854775808", "%u"], ["9223372036854775807", "%u"], ["-5", "%x"],
    ["-9223372036854775809", "%d"], ["0777", "%i"], ["09", "%i"], ["0b101", "%i"],
    ["1.5 2.5", "%e %E"], ["1e400 -1e400 1e-400", "%f %f %f"], ["0x1p3", "%f%s"],
    ["fffffffffffffffff", "%x"], ["-fffffffffffffffff", "%x"], ["7777777777777777777777777", "%o"],
    ["0xffffffffffffffff", "%i"], ["123456789012345678901234567890", "%f"],
    ["0.1000000000000000055511151231257827", "%f"], ["2.2250738585072011e-308", "%f"],
    ["4.9e-324", "%f"], ["1e-500", "%f"], [" \t\n 5", "%d"], [" \t\n 5", "%c"],
    ["\v5", "%d"], ["\f5", "%d"], ["\r5", "%d"], ["x5", " x%d"], ["5", "%d "], ["5 ", "%d "],
    ["abc", "%1s%1s%1s%1s"], ["abc", "%0s"], ["abc", "%0c"], ["12", "%0[0-9]"],
    ["abc", "%c%n"], ["abc", "%*c%c"], ["abc", "%*[a]%s"], ["abc", "%*n%s"], ["a", "%2\$s"],
    ["a b c", "%3\$s %2\$s %1\$s"], ["a b", "%1\$s %*s"], ["a b", "%*s %1\$s"], ["a", "%1\$n"],
    ["1a", "%i%s"], ["-", "%i"], ["0x", "%i"], ["0X", "%i"], ["0", "%i"], ["00", "%i"],
    ["-0", "%i"], ["+0x10", "%i"], ["-010", "%i"], ["0x10", "%2i"], ["0x10", "%3i"],
    ["010", "%2i"], ["1e5x", "%e%s"], ["1E5", "%f"], ["1.e5", "%f"], [".e5", "%f%s"],
    ["e5", "%f%s"], ["-e5", "%f%s"], ["1.5.5", "%f%s"], ["1,5", "%f%s"], ["  -  5", "%d"],
    ["12", "%1\$d %1\$d"], ["ab", "%[ab"], ["ab", "%[^"], ["ab", "%[^a"], ["a-c", "%[a-c]"],
    ["b", "%[a-c]"], ["-", "%[a-c-]"], ["]", "%[]]"], ["^", "%[\\^]"], ["\\", "%[\\]"],
    ["aB", "%[A-Z]%s"], ["aaa", "%2[a]%s"], ["ab", "%[a]b"], ["ab", "%[a] b"],
    ["123 456", "%d%n%d%n"], ["1", "%d%n"], ["", "%d%n"], ["", " "], [" ", "%d"], [" ", "%s"],
    [" ", "%c"], [" ", "%n"], ["", "%*d"], ["", "%%"], ["%", "%%"], ["a", "%%"],
];
foreach ($scan_fixed as [$s, $f]) {
    scan($s, $f, -1);
    $n = scan_vars($f);
    foreach (array_unique([max($n, 1), $n + 1, max($n - 1, 1)]) as $k) scan($s, $f, $k);
}

// Drawn inputs and formats.
$scan_in = ['12', '-7', '+3', '0', '007', '0x1f', '0X1F', '1f', 'ff', '777', '1.5', '-2.25e3',
    '.5', '5.', '1e', '1e+', '1e-5', 'abc', 'Abc', 'x', ' ', '  ', "\t", "\n", ',', '-', '+',
    '%', '9999999999999999999', '-9999999999999999999', '18446744073709551615', 'a-b', 'a]b',
    '^', "\u{e9}", "\0", '1,2', 'z9', 'inf', 'nan'];
$scan_specs = ['%d', '%i', '%x', '%X', '%o', '%u', '%s', '%c', '%e', '%f', '%g', '%E', '%D',
    '%n', '%[a-z]', '%[^ ]', '%[0-9]', '%[]a-]', '%[^,]', '%*d', '%*s', '%*c', '%2d', '%3s',
    '%1c', '%2c', '%4f', '%2x', '%3i', '%10s', '%ld', '%hd', '%Lf', ' ', ',', '-', '%%', 'x', 'a'];
for ($i = 0; $i < 10000; $i++) {
    $s = '';
    for ($k = mt_rand(0, 5); $k > 0; $k--) $s .= pick($scan_in) . pick(['', '', ' ', ',', '  ']);
    $f = '';
    for ($k = mt_rand(1, 4); $k > 0; $k--) $f .= pick($scan_specs) . pick(['', '', ' ', ',']);
    if (mt_rand(0, 9) === 0) {
        $n = 0;
        $f = preg_replace_callback('/%(?![%*])/', function () use (&$n) { $n++; return '%' . (mt_rand(0, 6) === 0 ? mt_rand(0, $n + 1) : $n) . '$'; }, $f);
    }
    $vars = mt_rand(0, 2) === 0 ? scan_vars($f) + mt_rand(-1, 1) : -1;
    scan($s, $f, $vars === 0 ? 1 : $vars);
}

// ---- str_getcsv ----

function csv(string $s, string $sep, string $enc, string $esc): void {
    $a = answer(function () use ($s, $sep, $enc, $esc) {
        return 'fields ' . toks(str_getcsv($s, $sep, $enc, $esc));
    });
    emit('csv ' . h($s) . ' ' . h($sep) . ' ' . h($enc) . ' ' . h($esc), $a);
}

$csv_fixed = ['', 'a', 'a,b', 'a,,b', ',', ',,', 'a,', ',a', '"a"', '"a,b",c', '"a""b",c',
    '"a\\"b",c', 'a"b,c', '"a"b,c', '"a" ,b', ' "a",b', '"a', '"', '""', '"""', '""""', 'a\\,b',
    '"a\\",b', "a\nb", "\"a\nb\",c", "a\r\nb", "a,b\n", "a,b\r\n", "\n", "\r", "a\0b", '"\\"',
    '"\\""', '\\"a"', "a,b\nc,d", ' a , b ', "\"a\"\n", "\"a\"\r\n", 'x"', '"x"y"z"', "\u{e9},\u{e9}"];
foreach ($csv_fixed as $s) {
    foreach ([[',', '"', '\\'], [',', '"', ''], [';', "'", '\\'], ["\t", '"', '"'], [',', '"', '#'],
        [',', ',', ''], ['"', '"', '\\'], [',', '"', ','], ["\n", '"', '\\']] as [$a, $b, $c]) {
        csv($s, $a, $b, $c);
    }
}
foreach ([['', '"', ''], ['ab', '"', ''], [',', '', ''], [',', 'ab', ''], [',', '"', 'ab'],
    ["\u{e9}", '"', '']] as [$a, $b, $c]) {
    csv('a,b', $a, $b, $c);
}
$csv_alpha = ['a', 'b', 'xy', ',', ',', ';', '"', '"', '"', "'", '\\', '\\', ' ', "\n", "\r",
    "\r\n", "\t", '#', "\0", "\u{e9}"];
for ($i = 0; $i < 6000; $i++) {
    $s = '';
    for ($k = mt_rand(0, 12); $k > 0; $k--) $s .= pick($csv_alpha);
    [$a, $b, $c] = pick([[',', '"', '\\'], [',', '"', ''], [',', '"', '\\'], [',', '"', ''],
        [';', "'", '\\'], ["\t", '"', '"'], [',', '"', '#'], [',', "'", "'"], ['#', '"', '\\']]);
    csv($s, $a, $b, $c);
}
// Enclosures doubled, closed early, escaped and left open, and the line ends after them.
foreach (['"a"', '"a""b"', '"a"""', '"a""""', '""', '""""', '""""""', '"a"b', '"a"b"c', '"a"b,c',
    '"a" ,c', '"a"x"y"z,c', '""b""', '""b"",c', '"a\\"b', '"a\\""', '"a\\"""', '"\\"', '"\\""',
    '"\\"""', 'x"y""z', "\"a\"\r\n", "\"a\"\r", "\"a\"\nb", "\"a\"\n,b", "\"a\nb\",c", "\"a\"\r\n,b",
    "a\r\n,b", "a\n,b", "a\r,b", "a\r\n\r\n,b", "\"a\"x\n,b", "\"a\" \n", '"a"""b', '"a""x"y',
    '" a " b', ' "a" ', "\t\"a\"", "\n\"a\"", "\v\"a\"", "\f\"a\"", "\r\n\r\n", "\n\n", "\"\r\n",
    "a\n", "a\r", "\n,", "a\n\n"] as $s) {
    foreach ([[',', '"', '\\'], [',', '"', '']] as [$a, $b, $c]) csv($s, $a, $b, $c);
}

// ---- fputcsv's line ----

function put(string $sep, string $enc, string $esc, string $eol, array $fields): void {
    $a = answer(function () use ($sep, $enc, $esc, $eol, $fields) {
        $m = fopen('php://memory', 'w+');
        $n = fputcsv($m, $fields, $sep, $enc, $esc, $eol);
        rewind($m);
        $t = stream_get_contents($m);
        if ($n !== strlen($t)) throw new Exception('fputcsv counted otherwise');
        return 'text ' . h($t);
    });
    emit('put ' . h($sep) . ' ' . h($enc) . ' ' . h($esc) . ' ' . h($eol) . ($fields ? ' ' . toks($fields) : ''), $a);
}

$put_fields = ['', 'a', 'a b', 'a,b', 'a"b', '"', '""', 'a\\b', 'a\\"b', '\\', "a\nb", "a\rb",
    "a\tb", ' a', 'a ', "\0", "\u{e9}", ';', "'", '#', 'x\\', '\\"', 1, -1, 0, 1.5, -0.0, 0.1 + 0.2,
    1e100, 1e15, 123456789012345.0, NAN, INF, null, true, false, [], [1]];
foreach ([[',', '"', '\\', "\n"], [',', '"', '', "\n"], [';', "'", '\\', "\r\n"],
    ["\t", '"', '"', ''], [',', '"', '#', 'EOL'], [' ', '"', '\\', "\n"]] as [$a, $b, $c, $d]) {
    foreach ($put_fields as $v) put($a, $b, $c, $d, [$v]);
    put($a, $b, $c, $d, []);
}
foreach ([['', '"', '', "\n"], ['ab', '"', '', "\n"], [',', '', '', "\n"], [',', 'ab', '', "\n"],
    [',', '"', 'ab', "\n"], [',', ',', '', "\n"], [',', '"', '"', "\n"], [',', '"', ',', "\n"]] as [$a, $b, $c, $d]) {
    put($a, $b, $c, $d, ['a', 'b"c', 'd,e']);
}
for ($i = 0; $i < 4000; $i++) {
    $fields = [];
    for ($k = mt_rand(0, 4); $k > 0; $k--) {
        if (mt_rand(0, 4) === 0) {
            $fields[] = pick($put_fields);
            continue;
        }
        $s = '';
        for ($j = mt_rand(0, 6); $j > 0; $j--) $s .= pick($csv_alpha);
        $fields[] = $s;
    }
    [$a, $b, $c, $d] = pick([[',', '"', '\\', "\n"], [',', '"', '', "\n"], [';', "'", '\\', "\r\n"],
        ["\t", '"', '"', "\n"], [',', '"', '#', "\n"], [' ', "'", '\\', '']]);
    put($a, $b, $c, $d, $fields);
}

// ---- version_compare ----

$ops = ['<', 'lt', '<=', 'le', '>', 'gt', '>=', 'ge', '==', '=', 'eq', '!=', '<>', 'ne'];
$bad_ops = ['', '===', 'LT', 'x', '=<', ' <', 'eq ', 'Lt'];
function vc(string $a, string $b): void {
    emit('vc ' . h($a) . ' ' . h($b), answer(fn() => 'int ' . version_compare($a, $b)));
}
function vco(string $a, string $b, string $op): void {
    emit('vco ' . h($a) . ' ' . h($b) . ' ' . h($op), answer(fn() => 'bool ' . (version_compare($a, $b, $op) ? 't' : 'f')));
}
$v_fixed = ['', '1', '1.0', '1.0.0', '1.0.1', '1.1', '1.10', '1.9', '1.01', '01', '1.00', '0',
    '00', '1.0.0.0', '5.3.0-dev', '5.3.0', '5.3.0alpha1', '5.3.0a1', '5.3.0beta2', '5.3.0b2',
    '5.3.0RC1', '5.3.0rc1', '5.3.0#1', '5.3.0pl1', '5.3.0p1', '5.3.0foo', '5.3.0-foo', '1.0-',
    '1.0.', '.1', '..1', '1..0', '1-0', '1_0', '1+0', '1+something', '1.0.0+build', 'dev',
    'alpha', 'a', 'beta', 'b', 'RC', 'rc', '#', 'pl', 'p', 'x', 'A', 'Alpha', 'DEV', 'Rc', '1a',
    '1b', '1#', '1p', '1pl', '1x', 'a1', '1 ', ' 1', '1 0', '1.2.3RC1', '1.2.3-RC.1', '4.3.2RC1',
    '1alpha', '1alphabeta', '1rc1rc', '10', '9', '1e3', '-1', '1.-1', '0.1', '0.01',
    '18446744073709551616', '9223372036854775807', '9223372036854775808', "1\x002", "\u{e9}"];
foreach ($v_fixed as $a) foreach ($v_fixed as $b) vc($a, $b);
$v_tok = ['0', '1', '2', '9', '10', '010', '99999999999999999999', 'dev', 'alpha', 'a', 'beta',
    'b', 'RC', 'rc', '#', 'pl', 'p', 'foo', 'A', 'x', 'Beta'];
$v_sep = ['.', '.', '.', '-', '_', '+', '', '', ' ', '..'];
function a_version(): string {
    global $v_tok, $v_sep;
    $s = '';
    for ($k = mt_rand(1, 5); $k > 0; $k--) $s .= pick($v_tok) . ($k > 1 ? pick($v_sep) : '');
    return $s;
}
for ($i = 0; $i < 6000; $i++) {
    $a = a_version();
    $b = mt_rand(0, 3) === 0 ? $a : a_version();
    vc($a, $b);
    vco($a, $b, pick($ops));
}
foreach (array_merge($ops, $bad_ops) as $op) {
    foreach ([['1', '2'], ['2', '1'], ['1', '1'], ['1.0', '1'], ['', ''], ['1.0rc1', '1.0']] as [$a, $b]) vco($a, $b, $op);
}
// Every pair of a vocabulary of odd forms: spaces, punctuation, a leading separator or #.
$v_grid = ['', '1', '2', '1.1', '1.0', 'x', 'foo', 'bar', 'b', 'beta', '#', 'p', 'pl', 'dev', 'x y',
    'x b', 'b x', 'x 1', '1 x', '1 1', '# 9', '#9', '9#', '1#', '1.#', '#.1', '1 ', ' 1', 'x  b',
    'a.b', 'x.b', 'x a', 'x dev', 'x p', 'x #', 'x rc', 'y b', ' b', 'b ', ' ', '  ', 'x b c', 'xb',
    'x!b', 'x#', '#x', 'x-b', '#.9', '#.0', '#.10', '#0', '#.x', '1.x', '9.#', '#1#', '#.1.#',
    'x.1', 'x1', 'x.x', '1.#.1', '#_1', '#-1', '#+1', '# 1', '#_x', '#a', '#.a', '#_a', '#.p',
    '#..1', '#.#', '##', '#_x 0.pl', '#_x.0', '#_x.pl', '#.x.pl', '#.x.0.pl', '-1', '_1', '.1',
    '-x', '1_x', '#_1_x', '1.p', '#.1.1', '.x', '1..1', '1.', '#.', '.', '..', '-', '#-'];
foreach ($v_grid as $a) foreach ($v_grid as $b) vc($a, $b);

// ---- strnatcmp, strnatcasecmp ----

function nat(string $a, string $b): void {
    emit('nat ' . h($a) . ' ' . h($b), answer(fn() => 'cmp ' . strnatcmp($a, $b) . ' ' . strnatcasecmp($a, $b)));
}
$n_fixed = ['', 'a', 'A', 'b', 'B', '0', '00', '000', '1', '01', '001', '10', '010', '2', '9',
    '09', 'img1', 'img01', 'img10', 'img12', 'img2', 'IMG2', 'x1y', 'x01y', 'x1y2', 'x1y10', ' 1',
    '  1', "\t1", '1 ', 'a b', 'a  b', 'ab', '1.5', '1.10', '1.05', '1.050', '0.5', '0.05', '.5',
    '-1', '-2', '+1', '1e3', '12345678901234567890', '12345678901234567891', '0012', '012',
    'a0', 'a00', 'a0b', 'a00b', "\0", "a\0", "\u{e9}", "\u{c9}", 'Z', 'z', '_', '~', '1a', '1A',
    'v1.2.3', 'v1.2.10', 'v1.02', 'x 1', 'x  1', 'x1 ', 'x0.1', 'x0.01', 'x00.1'];
foreach ($n_fixed as $a) foreach ($n_fixed as $b) nat($a, $b);
$n_tok = ['0', '00', '1', '01', '001', '9', '10', '0010', '123', 'a', 'A', 'b', 'Z', ' ', '  ',
    '.', '-', '_', "\t", 'x', 'X', "\u{e9}"];
for ($i = 0; $i < 8000; $i++) {
    $a = '';
    $b = '';
    for ($k = mt_rand(0, 4); $k > 0; $k--) $a .= pick($n_tok);
    for ($k = mt_rand(0, 4); $k > 0; $k--) $b .= pick($n_tok);
    if (mt_rand(0, 2) === 0) $b = $a . pick($n_tok);
    nat($a, $b);
}
// Whitespace before, between and after runs of digits, both ways round.
$n_grid = ['a', 'a ', 'a  ', 'a b', 'ab', 'a  b', ' a', '  a', "a\t", "a\t ", '1', '1 ', '1  ', '1 2',
    '12', ' 1', 'a 1', 'a1', 'ab ', 'a b ', 'x', ' ', "1\t", "1\t ", '01 Z', '1-', '01x0 ', '01x0   ',
    '1 x', '1  x', '0 ', '0  ', '00 1', '0 1', ' 0', '10 ', '010 ', "\n1", "1\n"];
foreach ($n_grid as $a) foreach ($n_grid as $b) nat($a, $b);

// ---- base64, hex, rot13 ----

function bytes(int $n): string {
    $s = '';
    for ($k = 0; $k < $n; $k++) $s .= chr(mt_rand(0, 255));
    return $s;
}
for ($n = 0; $n < 40; $n++) {
    foreach ([bytes($n), str_repeat("\xff", $n), str_repeat("\0", $n)] as $s) {
        emit('b64e ' . h($s), answer(fn() => 'text ' . h(base64_encode($s))));
        emit('bin2hex ' . h($s), answer(fn() => 'text ' . h(bin2hex($s))));
        emit('rot13 ' . h($s), answer(fn() => 'text ' . h(str_rot13($s))));
    }
}
function b64d(string $s): void {
    $one = answer(function () use ($s) { $r = base64_decode($s); return $r === false ? 'false' : 'text ' . h($r); });
    $two = answer(function () use ($s) { $r = base64_decode($s, true); return $r === false ? 'false' : 'text ' . h($r); });
    emit('b64d ' . h($s), "$one | $two");
}
$b_fixed = ['', 'YQ==', 'YQ=', 'YQ', 'Y', 'YWI=', 'YWI', 'YWJj', 'YW=Jj', 'YW==Jj', '=', '==',
    '===', 'YQ===', 'YQ== ', ' YQ==', "YQ==\n", "Y\nQ==", "Y Q = =", 'YQ=x', 'Y===', 'YR==',
    'YQ', 'YWJjZA', 'YWJjZA=', 'YWJjZA==', '+/+/', '-_-_', 'YQ==YQ==', 'YQ=YQ', '*', 'YQ*=',
    "YQ\0==", "\t", 'A', 'AA', 'AAA', 'AAAA', 'AB==', 'AAB=', '////', '/w==', '/x==', '/w', 'Zm9v',
    'Zm9vYg', 'Zm9vYmE', 'Zm9vYmFy', 'Zm9=vYmFy', "\u{e9}", 'YQ%3D%3D', 'YQ==\r\n'];
foreach ($b_fixed as $s) b64d($s);
$b_alpha = array_merge(str_split('ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/'),
    ['=', '=', '=', ' ', "\n", "\r", "\t", '-', '_', '.', '*', "\0", "\xff"]);
for ($i = 0; $i < 6000; $i++) {
    $s = '';
    for ($k = mt_rand(0, 14); $k > 0; $k--) $s .= mt_rand(0, 3) ? pick(array_slice($b_alpha, 0, 64)) : pick($b_alpha);
    if (mt_rand(0, 2) === 0) $s = base64_encode(bytes(mt_rand(0, 12)));
    if (mt_rand(0, 3) === 0) $s = rtrim($s, '=');
    b64d($s);
}
function hex2(string $s): void {
    emit('hex2bin ' . h($s), answer(function () use ($s) { $r = hex2bin($s); return $r === false ? 'false' : 'text ' . h($r); }));
}
foreach (['', '0', '00', 'ab', 'AB', 'aB', 'abc', 'zz', 'g0', '0g', ' 00', '00 ', '0x00', "\0\0",
    '-1', '+1', 'ffff', 'FfFf', '0123456789abcdefABCDEF', "\u{e9}0"] as $s) hex2($s);
for ($i = 0; $i < 2000; $i++) {
    $s = bin2hex(bytes(mt_rand(0, 8)));
    if (mt_rand(0, 3) === 0) $s = strtoupper($s);
    if (mt_rand(0, 5) === 0) $s = substr($s, 1);
    if (mt_rand(0, 5) === 0 && $s !== '') $s[mt_rand(0, strlen($s) - 1)] = pick(['g', 'x', ' ', 'G', "\0"]);
    hex2($s);
}

echo "cases $cases\nend\n";
