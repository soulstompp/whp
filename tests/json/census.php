<?php
// The census of json_encode, json_decode and json_validate: every case with PHP's own answer,
// written for whp/src/json/census.rs to compare. Rerun by inner-warren's docs/plans/whp/json.nu.
//
// encode <group> <flags> <depth> <tree>
// decode <group> <associative: t, f or n> <depth> <flags> x<text>
// validate <group> <depth> <flags> x<text>
// args <decode|validate> <depth> <flags>
// then: called <ids>, where JsonSerializable objects were asked; the answer (text x<bytes>,
// false, value <tree>, bool t|f, throw <code> <message>, ok, valueerror <message>); and
// last <code> <message>, json_last_error() and its message after the call, which each call
// finds at 10.
//
// A tree is written in tokens: n, t, f, i<int>, d<the double's bits>, s<bytes>, L<count> and its
// elements, M<count> and its keys (i<int> or s<bytes>) each before its value, O<count> likewise
// with s<bytes> keys, J<id> and the tree its jsonSerialize() returns, R (an array or object met
// inside itself), U (a resource), E (an enum case with no value). Bytes are written in hex.
// Messages escape a backslash and every byte outside printable ASCII as \xHH.

mt_srand(20261126);

function esc(string $s): string {
    return preg_replace_callback('/[^\x20-\x5b\x5d-\x7e]/', fn($m) => sprintf('\\x%02x', ord($m[0])), $s);
}

$called = [];
$cases = 0;

class J implements JsonSerializable {
    public function __construct(public int $id, public mixed $v) {}
    public function jsonSerialize(): mixed {
        global $called;
        $called[] = $this->id;
        return $this->v;
    }
}
enum Plain { case A; }
enum Named: string { case A = 'x/y'; }
enum Numbered: int { case A = 7; }

function tree(mixed $v): string {
    if ($v === null) return 'n';
    if ($v === true) return 't';
    if ($v === false) return 'f';
    if (is_int($v)) return 'i' . $v;
    if (is_float($v)) return 'd' . bin2hex(pack('E', $v));
    if (is_string($v)) return 's' . bin2hex($v);
    if (is_array($v)) {
        if (array_is_list($v)) {
            $p = ['L' . count($v)];
            foreach ($v as $x) $p[] = tree($x);
        } else {
            $p = ['M' . count($v)];
            foreach ($v as $k => $x) {
                $p[] = is_int($k) ? 'i' . $k : 's' . bin2hex($k);
                $p[] = tree($x);
            }
        }
        return implode(' ', $p);
    }
    if ($v instanceof J) return 'J' . $v->id . ' ' . tree($v->v);
    if ($v instanceof BackedEnum) return tree($v->value);
    if ($v instanceof UnitEnum) return 'E';
    if (is_resource($v)) return 'U';
    $p = ['O' . count(get_object_vars($v))];
    foreach ($v as $k => $x) {
        $p[] = 's' . bin2hex((string) $k);
        $p[] = tree($x);
    }
    return implode(' ', $p);
}

function sentinel(): void {
    json_decode('"\ud800"');
}

function last(): void {
    echo 'last ', json_last_error(), ' ', esc(json_last_error_msg()), "\n";
}

function enc(string $group, mixed $v, int $flags, int $depth = 512, ?string $t = null): void {
    global $called, $cases;
    $cases++;
    echo 'encode ', $group, ' ', $flags, ' ', $depth, ' ', $t ?? tree($v), "\n";
    sentinel();
    $called = [];
    try {
        $r = json_encode($v, $flags, $depth);
        $a = $r === false ? 'false' : 'text x' . bin2hex($r);
    } catch (JsonException $e) {
        $a = 'throw ' . $e->getCode() . ' ' . esc($e->getMessage());
    }
    if ($called) echo 'called ', implode(',', $called), "\n";
    echo $a, "\n";
    last();
}

function dec(string $group, string $text, ?bool $assoc = false, int $depth = 512, int $flags = 0): void {
    global $cases;
    $cases++;
    echo 'decode ', $group, ' ', $assoc === null ? 'n' : ($assoc ? 't' : 'f'), ' ', $depth, ' ', $flags, ' x', bin2hex($text), "\n";
    sentinel();
    try {
        $a = 'value ' . tree(json_decode($text, $assoc, $depth, $flags));
    } catch (JsonException $e) {
        $a = 'throw ' . $e->getCode() . ' ' . esc($e->getMessage());
    }
    echo $a, "\n";
    last();
}

function val(string $group, string $text, int $depth = 512, int $flags = 0): void {
    global $cases;
    $cases++;
    echo 'validate ', $group, ' ', $depth, ' ', $flags, ' x', bin2hex($text), "\n";
    sentinel();
    echo 'bool ', json_validate($text, $depth, $flags) ? 't' : 'f', "\n";
    last();
}

function args(string $fn, int $depth, int $flags): void {
    global $cases;
    $cases++;
    echo 'args ', $fn, ' ', $depth, ' ', $flags, "\n";
    try {
        if ($fn == 'decode') json_decode('1', false, $depth, $flags);
        else json_validate('1', $depth, $flags);
        echo "ok\n";
    } catch (ValueError $e) {
        echo 'valueerror ', esc($e->getMessage()), "\n";
    }
}

// ---------------------------------------------------------------------------------------------
// Drawn values

function utf8(int $cp): string {
    if ($cp < 0x80) return chr($cp);
    if ($cp < 0x800) return chr(0xc0 | $cp >> 6) . chr(0x80 | $cp & 0x3f);
    if ($cp < 0x10000) return chr(0xe0 | $cp >> 12) . chr(0x80 | $cp >> 6 & 0x3f) . chr(0x80 | $cp & 0x3f);
    return chr(0xf0 | $cp >> 18) . chr(0x80 | $cp >> 12 & 0x3f) . chr(0x80 | $cp >> 6 & 0x3f) . chr(0x80 | $cp & 0x3f);
}

function pick(array $a): mixed {
    return $a[mt_rand(0, count($a) - 1)];
}

const PIECES = ['a', 'Z', ' ', '/', '"', '\\', "\n", "\r", "\t", "\x08", "\x0c", "\x00", "\x01", "\x1f", "\x7f",
    '<', '>', '&', "'", 'é', '€', '𝄞', "\u{2028}", "\u{2029}", "\u{ffff}", "\u{10ffff}", "\u{80}", "\u{7ff}",
    "\xff", "\xc2", "\xe0\x80\x80", "\xed\xa0\x80", "\xc2\xc2\x80", "\xf4\x90\x80\x80", '12', '-3.5e2', ' 7', '0x1A',
    '1e999', '9223372036854775808', '-0', '1.0', '.5', '1.', '0777', '+1', '1e3', '-0.0', "\n12 ", "\x0b1", 'true', 'null'];

function draw_string(): string {
    $r = mt_rand(0, 9);
    if ($r == 0) return '';
    if ($r == 1) return pick(PIECES);
    $s = '';
    for ($i = mt_rand(1, 6); $i > 0; $i--) {
        $s .= match (mt_rand(0, 3)) {
            0 => utf8(pick([mt_rand(0x80, 0x7ff), mt_rand(0x800, 0xd7ff), mt_rand(0xe000, 0xffff), mt_rand(0x10000, 0x10ffff)])),
            1 => chr(mt_rand(0x20, 0x7e)),
            default => pick(PIECES),
        };
    }
    return $s;
}

function draw_float(): float {
    $r = mt_rand(0, 9);
    if ($r < 3) return pick([0.0, -0.0, 1.0, -1.0, 0.1, 0.5, 1e15, 1e16, 1e17, 1e-4, 1e-5, 1.5, 1e100, 5e-324,
        PHP_FLOAT_MAX, PHP_FLOAT_MIN, PHP_FLOAT_EPSILON, 123456789012345678.0, 0.1 + 0.2, 100.0, -1e-7, 9007199254740993.0]);
    if ($r < 6) {
        do {
            $x = unpack('E', pack('NN', mt_rand(0, 0xffffffff), mt_rand(0, 0xffffffff)))[1];
        } while (is_nan($x) || is_infinite($x));
        return $x;
    }
    return mt_rand() / mt_rand(1, mt_getrandmax()) * 10 ** mt_rand(-20, 20) * pick([1, -1]);
}

function draw_int(): int {
    return match (mt_rand(0, 3)) {
        0 => pick([0, 1, -1, 42, PHP_INT_MAX, PHP_INT_MIN, 255, -256]),
        1 => mt_rand(-1000000, 1000000),
        default => (mt_rand(0, 0x7fffffff) << 32 | mt_rand(0, 0xffffffff)) * pick([1, -1]),
    };
}

function draw_key(): int|string {
    return match (mt_rand(0, 4)) {
        0 => mt_rand(-3, 6),
        1 => draw_int(),
        2 => pick(['', 'a', 'b', '1', '01', '-0', 'é', "a\x00b", ' ', '/', '"']),
        default => draw_string(),
    };
}

$ids = 0;

// A drawn value: $faults allows INF, NAN, resources and plain enum cases among its leaves.
function draw_value(int $level, bool $faults): mixed {
    global $ids;
    $r = mt_rand(0, 99);
    if ($level >= 4 || $r < 55) {
        $s = mt_rand(0, 99);
        if ($faults && $s < 4) return pick([INF, -INF, NAN, fopen('php://memory', 'r'), Plain::A]);
        return match (true) {
            $s < 10 => null,
            $s < 16 => (bool) mt_rand(0, 1),
            $s < 36 => draw_int(),
            $s < 58 => draw_float(),
            $s < 62 => pick([Named::A, Numbered::A]),
            default => draw_string(),
        };
    }
    if ($r < 72) {
        $a = [];
        for ($i = mt_rand(0, 4); $i > 0; $i--) $a[] = draw_value($level + 1, $faults);
        return $a;
    }
    if ($r < 86) {
        $a = [];
        for ($i = mt_rand(0, 4); $i > 0; $i--) $a[draw_key()] = draw_value($level + 1, $faults);
        return $a;
    }
    if ($r < 94) {
        $a = [];
        for ($i = mt_rand(0, 3); $i > 0; $i--) {
            $k = draw_key();
            // A name starting with a NUL byte is no public property.
            if (!str_starts_with((string) $k, "\x00")) $a[$k] = draw_value($level + 1, $faults);
        }
        return (object) $a;
    }
    return new J(++$ids, draw_value($level + 1, $faults));
}

const ENCODE_FLAGS = [JSON_HEX_TAG, JSON_HEX_AMP, JSON_HEX_APOS, JSON_HEX_QUOT, JSON_FORCE_OBJECT,
    JSON_NUMERIC_CHECK, JSON_UNESCAPED_SLASHES, JSON_PRETTY_PRINT, JSON_UNESCAPED_UNICODE,
    JSON_PARTIAL_OUTPUT_ON_ERROR, JSON_PRESERVE_ZERO_FRACTION, JSON_UNESCAPED_LINE_TERMINATORS,
    JSON_INVALID_UTF8_IGNORE, JSON_INVALID_UTF8_SUBSTITUTE, JSON_THROW_ON_ERROR];

function draw_flags(array $from, int $percent): int {
    $f = 0;
    foreach ($from as $x) if (mt_rand(0, 99) < $percent) $f |= $x;
    return $f;
}

// Every combination of the flags in $from.
function combinations(array $from): array {
    $all = [0];
    foreach ($from as $x) foreach ($all as $f) $all[] = $f | $x;
    return $all;
}

// ---------------------------------------------------------------------------------------------
// Encoding

// Every flag that shapes text, in every combination, over values that hold each thing they shape.
$sink = ['a/b' => "<t> & 'q' \"d\" \\ \u{2028}\u{2029} é 𝄞 \x01\n", 'n' => ['12', '1.0', ' 7', '-0', '1e999', 'x'],
    'f' => [1.0, -0.0, 0.5, 1e17], 'l' => [[], [1, [2]], (object) []], 7 => true];
foreach (combinations([JSON_HEX_TAG, JSON_HEX_AMP, JSON_HEX_APOS, JSON_HEX_QUOT, JSON_FORCE_OBJECT,
    JSON_NUMERIC_CHECK, JSON_UNESCAPED_SLASHES, JSON_PRETTY_PRINT, JSON_UNESCAPED_UNICODE,
    JSON_PRESERVE_ZERO_FRACTION, JSON_UNESCAPED_LINE_TERMINATORS]) as $f) {
    enc('flags', $sink, $f);
}
// Every flag that shapes errors, in every combination, over values that hold each error.
$faulty = ['k' => "a\xffb", "b\xfe" => [INF, 2], 'c' => [[1.5]], 'u' => "\u{2028}é"];
foreach (combinations([JSON_PARTIAL_OUTPUT_ON_ERROR, JSON_INVALID_UTF8_IGNORE, JSON_INVALID_UTF8_SUBSTITUTE,
    JSON_THROW_ON_ERROR, JSON_UNESCAPED_UNICODE, JSON_PRETTY_PRINT, JSON_FORCE_OBJECT, JSON_NUMERIC_CHECK]) as $f) {
    foreach ([512, 2, 1, 0] as $d) enc('error-flags', $faulty, $f, $d);
}

// Each error, its order against the others, and what is asked of an object, under the flags
// that decide them.
$res = fopen('php://memory', 'r');
$r1 = [1];
$r1[] = &$r1;
$o1 = new stdClass;
$o1->x = $o1;
$o1->y = 2;
$errors = [
    [[INF, "\xff"], null], [["\xff", INF], null], [[INF, $res], null], [[$res, INF], null], [["\xff", $res], null],
    [[$res, "\xff"], null], [[INF, Plain::A], null], [[Plain::A, INF], null], [Plain::A, null], [$res, null], [NAN, null],
    [[new J(901, 1), INF, new J(902, 2)], null], [[INF, new J(903, 2)], null], [["\xff", new J(904, 2)], null],
    [[$res, new J(905, 2)], null], [[Plain::A, new J(906, [])], null],
    [[[INF]], null], [[[1], INF], null], [[[INF], 1], null], [[[[1]], INF], null], [[INF, [[1]]], null], [[["\xff"]], null],
    [[[new J(907, 1)]], null], [[["\xff"], [new J(908, 1)]], null], [["a" => INF, "\xff" => 1], null],
    [["\xff" => INF], null], [["\xff" => [INF]], null], [["\xff" => 1, "b" => 2], null], [[[]], null], [[[], [[]]], null],
    [new J(909, [1]), null], [new J(910, [[1]]), null], [[new J(911, [1])], null], [new J(912, 1), null],
    [new J(913, new J(914, [1])), null], [new stdClass, null], [(object) ['a' => [1]], null],
    [new J(915, new stdClass), null], [new J(916, [new J(917, INF), new J(918, "\xff"), new J(919, 3)]), null],
    [$r1, 'L2 i1 R'], [$o1, 'O2 s78 R s79 i2'], [[$o1, 1], 'L2 O2 s78 R s79 i2 i1'], [[$r1, "\xff"], 'L2 L2 i1 R sff'],
    [[INF, $r1], 'L2 d7ff0000000000000 L2 i1 R'],
    [Named::A, null], [[Numbered::A, Named::A], null],
];
foreach ($errors as [$v, $t]) {
    foreach (combinations([JSON_PARTIAL_OUTPUT_ON_ERROR, JSON_THROW_ON_ERROR, JSON_INVALID_UTF8_SUBSTITUTE]) as $f) {
        foreach ([512, 2, 1, 0, -1] as $d) enc('errors', $v, $f, $d, $t);
    }
}

// Depth: arrays, objects and what objects give, nested to each side of it.
foreach ([0, 1, 2, 3, 4] as $n) {
    $a = 1;
    $o = 1;
    $j = 1;
    for ($i = 0; $i < $n; $i++) {
        $a = [$a];
        $o = (object) ['k' => $o];
        $j = new J(++$ids, [$j]);
    }
    foreach ([-1, 0, 1, 2, 3, 4, 5] as $d) {
        foreach ([0, JSON_PARTIAL_OUTPUT_ON_ERROR] as $f) {
            enc('depth', $a, $f, $d);
            enc('depth', $o, $f, $d);
            enc('depth', $j, $f, $d);
            enc('depth', [$a, [], new stdClass], $f, $d);
        }
    }
}

// Strings: every byte, and sequences of every kind that are not UTF-8, under the flags that
// read them.
$seconds = [0x00, 0x41, 0x7f, 0x80, 0x8f, 0x90, 0x9f, 0xa0, 0xbf, 0xc0, 0xc2, 0xe0, 0xf0, 0xff];
$sequences = [];
for ($b = 0; $b < 256; $b++) $sequences[] = chr($b);
for ($b = 0xc0; $b < 0x100; $b++) foreach ($seconds as $c) $sequences[] = chr($b) . chr($c);
for ($b = 0xe0; $b < 0xf0; $b++) foreach ($seconds as $c) foreach ([0x41, 0x80, 0xbf, 0xc0] as $d) $sequences[] = chr($b) . chr($c) . chr($d);
for ($b = 0xf0; $b < 0xf8; $b++) foreach ($seconds as $c) foreach ([0x41, 0x80, 0xbf] as $d) foreach ([0x41, 0x80, 0xbf] as $e) $sequences[] = chr($b) . chr($c) . chr($d) . chr($e);
foreach ([0x7ff, 0x800, 0xd7ff, 0xe000, 0xfffd, 0xffff, 0x10000, 0x10ffff, 0x2027, 0x2028, 0x2029, 0x202a] as $cp) $sequences[] = utf8($cp);
foreach ($sequences as $q) {
    foreach ([JSON_INVALID_UTF8_SUBSTITUTE | JSON_UNESCAPED_UNICODE, JSON_INVALID_UTF8_SUBSTITUTE, JSON_INVALID_UTF8_IGNORE,
        JSON_PARTIAL_OUTPUT_ON_ERROR | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_LINE_TERMINATORS] as $f) {
        enc('utf8', "a{$q}b", $f);
    }
}
// What json_encode takes into one unit that is not UTF-8: each lead byte against the bytes that
// may follow it, first, second and third.
$follow = [0x41, 0x7f, 0x80, 0xbf, 0xc0, 0xc1, 0xc2, 0xdf, 0xe0, 0xef, 0xf0, 0xf4, 0xf5, 0xf8, 0xff];
$units = [];
foreach ([0xc2, 0xdf] as $b) foreach ($follow as $c) $units[] = chr($b) . chr($c);
foreach ([0xe0, 0xe1, 0xed, 0xef] as $b) foreach ([0xa0, 0x80, 0x9f, 0xbf, 0xc0, 0xc1, 0xf5, 0xff] as $c) foreach ($follow as $d) $units[] = chr($b) . chr($c) . chr($d);
foreach ([0xf0, 0xf1, 0xf4] as $b) foreach ([0x90, 0x80, 0x8f, 0xbf, 0xc0, 0xff] as $c) foreach ([0x80, 0xbf, 0xc0, 0xff] as $d) foreach ($follow as $e) $units[] = chr($b) . chr($c) . chr($d) . chr($e);
foreach ($units as $q) {
    foreach ([JSON_INVALID_UTF8_SUBSTITUTE | JSON_UNESCAPED_UNICODE, JSON_INVALID_UTF8_IGNORE] as $f) {
        enc('utf8-units', "a{$q}b", $f);
    }
}

// Numeric strings under JSON_NUMERIC_CHECK.
foreach (['0', '-0', '+0', '00', '1', ' 1', '1 ', "\t1\n", "\x0b1\x0c", '1.', '.1', '.', '-.5e-3', '1e3', '1E3', '1e+3', '1e-3',
    '1e', '1e+', '0x1A', '0b1', '1_000', '9223372036854775807', '9223372036854775808', '-9223372036854775808',
    '-9223372036854775809', '1e308', '1e309', '-1e309', '4.9e-324', '1e-400', 'inf', 'NAN', '1.0', '-0.0', '0.1',
    '123456789012345678901234567890', ' ', '', 'abc', '1abc', '१', "1\x00"] as $s) {
    foreach ([JSON_NUMERIC_CHECK, JSON_NUMERIC_CHECK | JSON_PRESERVE_ZERO_FRACTION] as $f) {
        enc('numeric', [$s], $f);
    }
}

// Drawn values under drawn flags.
for ($i = 0; $i < 3000; $i++) {
    $v = draw_value(0, mt_rand(0, 3) == 0);
    for ($k = 0; $k < 3; $k++) {
        enc('drawn', $v, draw_flags(ENCODE_FLAGS, 30), mt_rand(0, 4) == 0 ? mt_rand(0, 4) : 512);
    }
}

// ---------------------------------------------------------------------------------------------
// Decoding

const DECODE_FLAGS = [JSON_OBJECT_AS_ARRAY, JSON_BIGINT_AS_STRING, JSON_INVALID_UTF8_IGNORE,
    JSON_INVALID_UTF8_SUBSTITUTE, JSON_THROW_ON_ERROR];

function decode_all(string $group, string $text): void {
    foreach ([[false, 0], [true, 0], [null, JSON_OBJECT_AS_ARRAY], [null, 0]] as [$a, $f]) dec($group, $text, $a, 512, $f);
    dec($group, $text, false, 512, JSON_THROW_ON_ERROR);
    val($group, $text);
}

$texts = ['', ' ', '[1}', '{"a":1]', '[1,]', '{"a"}', '01', '-', '1.', '.5', '1e', '"\u00"', '"\ud800"', '"\udc00"',
    '"\ud800\u0041"', "\"\x01\"", "\"\xff\"", '[[1]]', 'nul', 'true false', '{"\u0000a":1}', '{"":1}', '  1  ', "\x0b1",
    '"\x"', '{"a":1,}', '[', '{', '"abc', "[1]\x00", '1 2', "\xef\xbb\xbf1", '{"a" 1}', '{1:1}', "[1,\n2,\n  x]",
    "{\"\\u0000a\":1\x01", "{\"\\u0000a\"\x01", "{\"\\u0000a\":\x01", "{\"\\u0000a\":1", "{\"\\u0000a\":[1,\x01",
    "{\"\\u0000a\":1}\"\xff\"", "{\"a\":1,\"\\u0000a\":1\x01", '[1,}', '{"a":1,]', '{,}', '[,]', "\xff", "1\xff",
    "1 \"\xff\"", "1 \"\\ud800\"", '1 "abc', "\xc2\xa01", "1\x7f", "01\"\xff\"", "0\"\xff\"", "-\"\xff\"", "[1]\"\xff\"",
    '"\u004G"', '"\uD800\u004G"', '"\uD800\n"', '"\uD800\u"', "\"\\uD800\x01\"", "\"\\uD800\xff\"", '"\uD800', '"\\',
    '"\u12', '"\uD800\uDBFF"', '"\uDBFF\uDFFF"', '"\udbff\udfff"', "[\"\\uD800\", \"\xff\"]", "\"\xff\\uD800\"",
    "\"\xff\x01\"", "\"\x01\xff\"", "\"\xff\\x\"", "\"\\x\xff\"", 'tRue', 'NULL', 'nulll', 'truefalse', '1e5x',
    '-0e-0', '0.0e00', '1E+0', '--1', '+1', '[-]', '[1] x', '[1] [', ']', '}', '[1:2]', '{"a":1:2}', '[1,2}',
    '{"a":[1}', '[{"a":1]', '[{"a":1]]', '{"a":[1}}', '[}', '{]', '{"a":]', '[1]]', '{}}', 'TRUE', 'null', ' null ',
    'NaN', 'Infinity', "'a'", '"\u0000"', "\"\x7f\"", '"\U0041"', " \t\n\r[ 1 , 2 ] \r\n\t ", "[1,\x0c2]",
    '"\/\b\f\n\r\t\"\\\\\u0041\u00E9\uD834\uDD1E"', '{"a":1,"b":2,"a":3}', '{"1":1,"01":2,"1":3, "-0": 4, "-1":5}',
    '{"9223372036854775807":1,"9223372036854775808":2,"-9223372036854775808":3}', '{"a":{"a":{"a":[]}}}', '[]', '{}',
    '[{}]', '{"":{"":""}}', '{"a\u0000":1}', '[{"\u0000a":1}]', '{"\u0000":1}', '{"\ud800":1}', '{"a":"\ud800"}',
    "{\"\xff\":1}", "{\"a\":1}\x00", "\x00", "[\"a\" \"b\"]", '[true,false,null]', '[1.5e3,-0,-0.0,0e0]', '{"a":true,}',
    '"\u00e9\u20ac\ud834\udd1e"', '"\u0080\u07ff\u0800\uffff"', '"a\u2028b"'];
foreach ($texts as $t) decode_all('texts', $t);
foreach ($texts as $t) foreach ([JSON_INVALID_UTF8_IGNORE, JSON_INVALID_UTF8_SUBSTITUTE, JSON_INVALID_UTF8_IGNORE | JSON_INVALID_UTF8_SUBSTITUTE] as $f) {
    dec('texts-utf8', $t, true, 512, $f);
    if ($f == JSON_INVALID_UTF8_IGNORE) val('texts-utf8', $t, 512, $f);
}

// Numbers in every form, and their neighbours that are not numbers.
$numbers = ['0', '-0', '1', '-1', '9223372036854775807', '9223372036854775808', '-9223372036854775808',
    '-9223372036854775809', '18446744073709551616', '99999999999999999999999', '-99999999999999999999999',
    '00', '01', '-01', '1.', '.1', '1.e1', '1e', '1e+', '1E-', '1e1', '1E1', '1e+1', '1e-1', '1.5', '-1.5e-10',
    '0.1', '1e308', '1e309', '-1e309', '1e-324', '2e-324', '4.9e-324', '2.2250738585072014e-308', '1e-400',
    '0.30000000000000004', '9007199254740993', '9007199254740993.0', '123456789012345678901234567890.5',
    '1' . str_repeat('0', 400), '0.' . str_repeat('0', 400) . '1', '1' . str_repeat('0', 400) . 'e-400', '-', '+1',
    '1.5.3', '1e5e5', '0x10', 'Infinity', '-Infinity', '1_000', '١'];
for ($i = 0; $i < 600; $i++) {
    $n = (mt_rand(0, 3) == 0 ? '-' : '') . (mt_rand(0, 4) == 0 ? '0' : mt_rand(1, 9) . substr(str_repeat((string) mt_rand(), 3), 0, mt_rand(0, 24)));
    if (mt_rand(0, 1)) $n .= '.' . substr(str_repeat((string) mt_rand(), 3), 0, mt_rand(1, 20));
    if (mt_rand(0, 2) == 0) $n .= pick(['e', 'E']) . pick(['', '+', '-']) . mt_rand(0, pick([9, 99, 400]));
    $numbers[] = $n;
}
for ($i = 0; $i < 300; $i++) $numbers[] = var_export(draw_float(), true);
foreach ($numbers as $n) {
    foreach ([0, JSON_BIGINT_AS_STRING] as $f) {
        dec('numbers', $n, false, 512, $f);
        dec('numbers', "[$n]", true, 512, $f);
    }
}

// Escapes: every kind of \u, paired and not.
$units = [0x0000, 0x001f, 0x0020, 0x0041, 0x007f, 0x0080, 0x07ff, 0x0800, 0xd7ff, 0xd800, 0xdbff, 0xdc00, 0xdfff, 0xe000, 0xfffd, 0xffff];
foreach ($units as $u) {
    foreach ([sprintf('%04x', $u), sprintf('%04X', $u)] as $h) {
        dec('escapes', "\"a\\u{$h}b\"");
        foreach ($units as $v) dec('escapes', sprintf('"\\u%s\\u%04x"', $h, $v));
    }
}
foreach (['\\"', '\\\\', '\\/', '\\b', '\\f', '\\n', '\\r', '\\t', '\\u', '\\U', '\\x', '\\a', '\\0', '\\ ', "\\\n", '\\\'',
    '\\u1', '\\u12', '\\u123', '\\u123g', '\\ud800\\', '\\ud800\\n', '\\ud800\\udc0', '\\ud800\\udc0g', '\\ud800\\ud800\\udc00'] as $e) {
    dec('escapes', "\"$e\"");
    dec('escapes', "\"$e");
    dec('escapes', "[\"$e\",\x01]");
}

// Every byte inside a string and outside one, and sequences that are not UTF-8, under the flags
// that read them.
foreach ($sequences as $q) {
    foreach ([0, JSON_INVALID_UTF8_IGNORE, JSON_INVALID_UTF8_SUBSTITUTE, JSON_INVALID_UTF8_IGNORE | JSON_INVALID_UTF8_SUBSTITUTE] as $f) {
        dec('utf8', "\"a{$q}b\"", false, 512, $f);
    }
    dec('utf8-outside', "[1,{$q}]");
    dec('utf8-outside', "[1,{$q}]", false, 512, JSON_INVALID_UTF8_IGNORE);
    val('utf8', "\"a{$q}b\"", 512, JSON_INVALID_UTF8_IGNORE);
}

// Depth, to each side of it, and the reader's own stack, to each side of its end.
foreach ([1, 2, 3, 4, 5] as $n) {
    foreach ([str_repeat('[', $n) . str_repeat(']', $n), str_repeat('[', $n) . '1' . str_repeat(']', $n),
        str_repeat('{"a":', $n) . '1' . str_repeat('}', $n), str_repeat('[{}', $n) . str_repeat(']', $n)] as $t) {
        foreach ([1, 2, 3, 4, 5, 6, 7] as $d) {
            dec('depth', $t, true, $d);
            dec('depth', $t, false, $d, JSON_THROW_ON_ERROR);
            val('depth', $t, $d);
        }
    }
}
$shapes = [
    [4998, fn($n) => str_repeat('[', $n) . str_repeat(']', $n)],
    [4998, fn($n) => str_repeat('[', $n) . '1' . str_repeat(']', $n)],
    [4997, fn($n) => str_repeat('[', $n) . '{}' . str_repeat(']', $n)],
    [4996, fn($n) => str_repeat('[', $n) . '{"a":1}' . str_repeat(']', $n)],
    [2499, fn($n) => str_repeat('{"a":', $n) . '1' . str_repeat('}', $n)],
    [2499, fn($n) => str_repeat('[1,', $n) . '1' . str_repeat(']', $n)],
    [2499, fn($n) => str_repeat('[1,2,', $n) . '"x"' . str_repeat(']', $n)],
    [1666, fn($n) => str_repeat('{"b":1,"a":', $n) . '1' . str_repeat('}', $n)],
    [1666, fn($n) => str_repeat('[{"a":', $n) . '1' . str_repeat('}]', $n)],
    [4998, fn($n) => str_repeat('[', $n) . "\x01"],
    [4998, fn($n) => str_repeat('[', $n) . '}'],
    [2499, fn($n) => str_repeat('{"a":', $n) . '{"\u0000":1}' . str_repeat('}', $n)],
];
foreach ($shapes as [$at, $mk]) {
    foreach ([$at, $at + 1] as $n) {
        $t = $mk($n);
        dec('stack', $t, false, 2147483647);
        val('stack', $t, 2147483647);
        dec('stack', $t, true, $n);
    }
}

// Texts drawn from drawn values, read under drawn flags; then the same texts broken.
$drawn = [];
for ($i = 0; $i < 2500; $i++) {
    $drawn[] = json_encode(draw_value(0, false), draw_flags([JSON_PRETTY_PRINT, JSON_UNESCAPED_UNICODE, JSON_UNESCAPED_SLASHES,
        JSON_FORCE_OBJECT, JSON_PRESERVE_ZERO_FRACTION, JSON_HEX_TAG, JSON_HEX_QUOT], 30) | JSON_PARTIAL_OUTPUT_ON_ERROR);
}
foreach ($drawn as $t) {
    dec('drawn', $t, pick([true, false, null]), mt_rand(0, 4) == 0 ? mt_rand(1, 5) : 512, draw_flags(DECODE_FLAGS, 30));
}
$alphabet = ['[', ']', '{', '}', ':', ',', '"', '\\', '/', 'u', '0', '1', '9', 'a', 'F', '.', 'e', 'E', '+', '-', 'n',
    't', 'f', 'l', ' ', "\t", "\n", "\r", "\x00", "\x01", "\x1f", "\x7f", "\x80", "\xbf", "\xc2", "\xe0", "\xed",
    "\xf0", "\xff", '\ud800', '\udc00', '\u0000', '1e999', '"\u0000a":', 'true', 'null', '""', '[]', '{}'];
for ($i = 0; $i < 6000; $i++) {
    $t = pick($drawn);
    for ($k = mt_rand(1, 3); $k > 0; $k--) {
        $at = mt_rand(0, strlen($t));
        $t = match (mt_rand(0, 2)) {
            0 => substr($t, 0, $at) . pick($alphabet) . substr($t, $at),
            1 => substr($t, 0, $at) . pick($alphabet) . substr($t, $at + 1),
            default => substr($t, 0, $at) . substr($t, $at + 1),
        };
    }
    $a = pick([true, false, null]);
    $f = draw_flags(DECODE_FLAGS, 25);
    dec('broken', $t, $a, mt_rand(0, 4) == 0 ? mt_rand(1, 5) : 512, $f);
    val('broken', $t, mt_rand(0, 4) == 0 ? mt_rand(1, 5) : 512, $f & JSON_INVALID_UTF8_IGNORE);
}

// The arguments json_decode and json_validate refuse.
foreach ([PHP_INT_MIN, -1, 0, 1, 2147483647, 2147483648, PHP_INT_MAX] as $d) {
    args('decode', $d, 0);
    foreach ([0, 1, 2, JSON_INVALID_UTF8_IGNORE, JSON_INVALID_UTF8_SUBSTITUTE, JSON_THROW_ON_ERROR, JSON_INVALID_UTF8_IGNORE | 1, -1, 1 << 40] as $f) {
        args('validate', $d, $f);
    }
}

echo 'cases ', $cases, "\n";
echo "end\n";
