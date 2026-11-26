<?php
// The census of whp's string functions: PHP's own answers over drawn and edge inputs, one call a
// line, that whp/src/strings/census.rs compares with the module. A line is the function, its
// arguments and, after `=`, what it gave; after `~` instead, the length and CRC-32 of what it
// gave, for a long answer. A value is `s` and its bytes in hex, `i` and an int, `b0` or `b1`, `n`
// for null, `f` and a float's bits in hex, or `a[` its key:value pairs joined by `,` `]`, and an
// array's digest is that of this form; a long argument is `r` a count `:` the bytes repeated, or
// `c[` the strings joined `]`. A throw is `!` its class `:` its message in hex; a warning, a
// notice or a deprecation is `w`.
mt_srand(20261126);

$warned = false;
set_error_handler(function () use (&$warned) { $warned = true; return true; });

// A long argument: `$unit` repeated `$n` times.
final class Rep { function __construct(public string $unit, public int $n) {} }
// A long argument: the strings one after the other.
final class Cat { function __construct(public array $parts) {} }

function arg($a) {
    if ($a instanceof Rep) return str_repeat($a->unit, $a->n);
    if ($a instanceof Cat) return implode('', array_map('arg', $a->parts));
    return $a;
}

function enc($v): string {
    if ($v instanceof Rep) return 'r' . $v->n . ':' . bin2hex($v->unit);
    if ($v instanceof Cat) return 'c[' . implode(',', array_map('enc', $v->parts)) . ']';
    if (is_string($v)) return 's' . bin2hex($v);
    if (is_int($v)) return 'i' . $v;
    if (is_bool($v)) return $v ? 'b1' : 'b0';
    if ($v === null) return 'n';
    if (is_float($v)) return 'f' . bin2hex(strrev(pack('d', $v)));
    if (is_array($v)) {
        $o = [];
        foreach ($v as $k => $x) $o[] = enc($k) . ':' . enc($x);
        return 'a[' . implode(',', $o) . ']';
    }
    throw new Exception('a value census.php does not write');
}

// One call of `$f` on `$args`, written as a line; `$digest` writes a string it gives as its
// length and CRC-32.
function call(string $f, array $args, bool $digest = false): void {
    global $warned;
    $warned = false;
    $real = array_map('arg', $args);
    try {
        $r = $f(...$real);
        if ($f === 'similar_text') { similar_text($real[0], $real[1], $p); $r = [$r, $p]; }
        $d = is_string($r) ? $r : enc($r);
        $out = $warned ? '= w' : ($digest || strlen($d) > 160 ? '~ ' . strlen($d) . ':' . sprintf('%08x', crc32($d)) : '= ' . enc($r));
    } catch (Throwable $e) {
        $out = $warned ? '= w' : '= !' . get_class($e) . ':' . bin2hex($e->getMessage());
    }
    echo $f, ' ', implode(' ', array_map('enc', $args)), ' ', $out, "\n";
}

function pick(array $a) { return $a[mt_rand(0, count($a) - 1)]; }

// A string of `$n` pieces drawn from `$pieces`.
function draw(array $pieces, int $n): string {
    $s = '';
    for ($i = 0; $i < $n; $i++) $s .= pick($pieces);
    return $s;
}

$bytes = [];
for ($b = 0; $b < 256; $b++) $bytes[] = chr($b);
$odd = ['', "\0", "a\0b", "\x80", "\xff", "\xc3\xa9", str_repeat('a', 300), str_repeat("\xfe\x01", 70)];
$line = "The quick brown fox, jumps over the lazy dog's back-end.\n";
$long = new Rep($line, 2000);
$turned = substr($line, 21) . substr($line, 0, 21);

// The entity functions.
$doctypes = [ENT_HTML401, ENT_XML1, ENT_XHTML, ENT_HTML5];
$charsets = ['UTF-8', 'ISO-8859-1', 'ISO-8859-5', 'ISO-8859-15', 'cp866', 'cp1251', 'cp1252',
    'KOI8-R', 'BIG5', 'GB2312', 'BIG5-HKSCS', 'Shift_JIS', 'EUC-JP', 'MacRoman'];
$spellings = ['', 'utf-8', 'uTf-8', 'UTF8', 'utf-8 ', 'latin1', 'iso8859-1', 'ISO8859-15', 'IBM866',
    '866', 'WIN-1251', 'windows-1252', '1252', 'koi8-ru', 'Koi8R', '950', '936', 'big5-hkscs',
    'sjis-WIN', 'CP932', '932', 'EUCJP-win', 'macroman', 'x', 'ISO-8859-2'];
$names = [];
foreach ($doctypes as $d) foreach (get_html_translation_table(HTML_ENTITIES, ENT_QUOTES | $d) as $v) $names[] = substr($v, 1, -1);
$names = array_values(array_unique($names));
$cps = [0, 9, 10, 11, 12, 13, 31, 32, 34, 38, 39, 60, 62, 65, 127, 128, 133, 159, 160, 233, 255,
    256, 1025, 8364, 0xD7FF, 0xD800, 0xDFFF, 0xE000, 0xFDD0, 0xFDEF, 0xFFFD, 0xFFFE, 0xFFFF,
    0x10000, 0x1FFFE, 0x10FFFF, 0x110000, 99999999999];
$refs = function () use ($names, $cps) {
    $cp = mt_rand(0, 3) ? pick($cps) : mt_rand(0, 0x10FFFF);
    $n = pick($names);
    switch (mt_rand(0, 9)) {
        case 0: return "&#$cp;";
        case 1: return '&#x' . dechex($cp) . ';';
        case 2: return '&#X' . strtoupper(dechex($cp)) . ';';
        case 3: return '&#000' . $cp . ';';
        case 4: return "&$n";
        case 5: return '&' . strtoupper($n) . ';';
        case 6: return pick(['&#;', '&#x;', '&;', '&#65', '&#x41', '&#a;', '& amp;', '&&amp;', '&am;', '&quot', '&#-1;', '&#+65;']);
        default: return "&$n;";
    }
};
$pieces = ['&', '<', '>', '"', "'", 'a', 'b', ' ', 'fj', 'é', "\xe9", "\x80", "\xc3", "\xff",
    "\0", "\x7f", "\x0b", "\x0c", "\r", "\n", "\t", '€', "\u{FFFE}", "\u{FDD0}", "\u{1FFFE}",
    "<\u{20D2}", "=\u{20E5}", "\xed\xa0\x80", "\xf4\x90\x80\x80", "\xc0\x80", "\xe2\x82", "\xe2\x82a",
    "\xf0\x9f\x98", "\xf0\x9f\x98\x80", "\x8e\xa1", "\x81\x40", "\xa4\x40", "\xd0\xb6", '¤', 'Ж'];
$text = function () use ($pieces, $refs) {
    $s = '';
    $n = mt_rand(0, 8);
    for ($i = 0; $i < $n; $i++) $s .= mt_rand(0, 2) ? pick($pieces) : $refs();
    return $s;
};
for ($flags = 0; $flags < 256; $flags++) {
    if ($flags & 64) continue;
    foreach ($charsets as $cs) {
        for ($k = 0; $k < 2; $k++) {
            call('htmlentities', [$text(), $flags, $cs, (bool) mt_rand(0, 1)]);
            call('htmlspecialchars', [$text(), $flags, $cs, (bool) mt_rand(0, 1)]);
            call('html_entity_decode', [$text(), $flags, $cs]);
        }
    }
}
foreach ($spellings as $cs) {
    for ($k = 0; $k < 4; $k++) {
        call('htmlentities', [$text(), pick([3, 11, 51, 59, 179]), $cs, true]);
        call('html_entity_decode', [$text(), pick([3, 11, 51, 59, 179]), $cs]);
    }
    call('get_html_translation_table', [1, 3, $cs], true);
}
foreach (array_merge($names, ['amp', 'lt', 'gt', 'quot', 'apos', 'nbsp', 'AMP', 'LT', 'Amp', 'NBSP']) as $n) {
    foreach ($doctypes as $d) call('html_entity_decode', ["&$n;", ENT_QUOTES | $d, 'UTF-8']);
}
for ($b = 0; $b < 256; $b++) {
    foreach ([ENT_QUOTES, ENT_QUOTES | ENT_HTML5 | ENT_DISALLOWED, ENT_NOQUOTES | ENT_XML1 | ENT_DISALLOWED] as $f) {
        foreach ($charsets as $cs) {
            call('htmlentities', [chr($b) . 'x', $f, $cs, true]);
            call('htmlspecialchars', [chr($b), $f, $cs, true]);
        }
    }
}
for ($i = 0; $i < 2000; $i++) {
    $cp = mt_rand(0, 1) ? mt_rand(0, 0x3000) : mt_rand(0, 0x10FFFF);
    foreach ($doctypes as $d) {
        call('html_entity_decode', ["&#$cp;&#x" . dechex($cp) . ';', ENT_QUOTES | $d, pick($charsets)]);
        if ($cp < 0xD800 || $cp > 0xDFFF) call('htmlentities', [mb_chr($cp, 'UTF-8'), ENT_QUOTES | ENT_DISALLOWED | $d, 'UTF-8', true]);
    }
}
foreach ([0, 1, 2, -1, 5] as $table) {
    foreach ([0, 1, 2, 3, 4, 8, 51, 48, 16, 32, 128, 179] as $f) {
        foreach ($charsets as $cs) call('get_html_translation_table', [$table, $f, $cs], true);
    }
}
foreach ($odd as $s) {
    call('htmlentities', [$s, 11, 'UTF-8', true]);
    call('html_entity_decode', [$s, 11, 'UTF-8']);
}
// How UTF-8 that is not a character is read: each byte from 0x80 as a lead, two bytes after it.
$after = [0x41, 0x80, 0xa0, 0xbf, 0xc0, 0xc2, 0xe0];
for ($l = 0x80; $l < 0x100; $l++) foreach ($after as $x) foreach ($after as $y) {
    call('htmlspecialchars', [chr($l) . chr($x) . chr($y) . "\x80A", ENT_NOQUOTES | ENT_SUBSTITUTE, 'UTF-8', true]);
}
call('htmlentities', [new Rep($line . "&<>'\"é", 2000), 59, 'UTF-8', true], true);
call('html_entity_decode', [new Rep('&amp;&lt;&eacute;&#233;x', 20000), 59, 'UTF-8'], true);

// The algorithms.
$words = ['', 'a', 'Robert', 'Rupert', 'Rubin', 'Ashcraft', 'Ashcroft', 'Tymczak', 'Pfister',
    'Honeyman', 'Lloyd', 'knight', 'gnome', 'pneumonia', 'wright', 'white', 'xylophone', 'aero',
    'Thompson', 'school', 'science', 'dodge', 'edge', 'ghost', 'laugh', 'though', 'sign',
    'signed', 'phone', 'quick', 'shoe', 'nation', 'thatch', 'which', 'yellow', 'Wayne', 'box',
    'zebra', 'chemistry', 'Christ', 'cia', 'scythe', 'dumb', 'bomb', 'crumb', 'Michael', 'judge',
    'agh', 'gh', 'ght', 'ghx', 'gnat', 'gned', 'digger', 'aggie', 'tch', 'ach', 'sch', 'Schmidt',
    'tia', 'tio', 'sio', 'sia', 'wh', 'wr', 'x', 'kn', 'ae', 'pn', 'gn', 'h', 'ha', 'ah', 'aha',
    'cc', 'cci', 'accept', 'bb', 'zz', 'O\'Brien', 'Mc-Donald', 'hello world', '123', 'a1b2',
    "na\xefve", "\xc3\xa9t\xc3\xa9", "A\0B", 'thumb', 'wheel', 'vowel', 'yay', 'yew', 'cy', 'ci',
    'ce', 'sci', 'sce', 'scy', 'dg', 'dge', 'dgy', 'dgi', 'gi', 'ge', 'gy', 'ggi', 'kk', 'ck',
    'sh', 'th', 'ph', 'gha', 'ghe', 'ugh', 'Hugh', 'Bach', 'MacHine', 'mb', 'mbx', 'xx', 'ww',
    'yy', 'hh', 'Euler', 'Iain', 'Oona', 'Ute', 'fjord', 'jive', 'quiver', 'rhythm', 'vervet',
    'Raphael', 'Joseph', 'Quentin', 'Vaughn', 'Freud', 'Jacques', 'tchotchke', 'Rjr', 'aqua'];
$letters = str_split('abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ  -\'1');
for ($i = 0; $i < 8000; $i++) $words[] = draw($letters, mt_rand(1, 10));
foreach ($words as $w) {
    call('soundex', [$w]);
    call('metaphone', [$w, 0]);
    call('metaphone', [$w, mt_rand(1, 5)]);
}
call('metaphone', ['knight', -1]);
call('soundex', [$long], true);
call('metaphone', [$long, 0], true);

$ab = str_split('aabbc d');
for ($i = 0; $i < 3000; $i++) {
    $a = draw($ab, mt_rand(0, 12));
    $b = draw($ab, mt_rand(0, 12));
    call('similar_text', [$a, $b]);
    call('levenshtein', [$a, $b]);
    call('levenshtein', [$a, $b, mt_rand(0, 5), mt_rand(0, 5), mt_rand(0, 5)]);
}
foreach ([['', ''], ['', 'abc'], ['abc', ''], ['World', 'Word'], ['Hello', 'World'], ["a\0b", "a\0c"], ["\xff\x80", "\x80\xff"]] as [$a, $b]) {
    call('similar_text', [$a, $b]);
    call('levenshtein', [$a, $b]);
    call('levenshtein', [$a, $b, -3, 7, PHP_INT_MAX]);
    call('levenshtein', [$a, $b, PHP_INT_MAX, PHP_INT_MAX, PHP_INT_MAX]);
}
call('similar_text', [new Rep($line, 50), new Rep($turned, 50)]);
call('levenshtein', [new Rep($line, 30), new Rep($turned, 30)]);

$qp = ['=', ' ', "\t", "\r\n", "\r", "\n", ' ', ' ', 'a', 'b', 'a', '=4', '=41', '=4g', '=\r\n', "= \r\n", "=\n", "=\t\n", '=  x', '=ZZ', '=e9', '=E9', 'é', "\0", "\x7f", "\x80", "\xff", "\x1f", '~', '`', '!'];
for ($i = 0; $i < 2000; $i++) {
    $s = draw($qp, mt_rand(0, 60));
    call('quoted_printable_encode', [$s]);
    call('quoted_printable_decode', [$s]);
    $u = draw($bytes, mt_rand(0, 60));
    call('convert_uuencode', [$u]);
    call('convert_uudecode', [convert_uuencode($u)]);
    call('convert_uudecode', [$s]);
}
foreach (array_merge($odd, [str_repeat(' ', 80), str_repeat('a', 75) . ' ', str_repeat('=', 30), "a \r\nb", "a \n", "a \r", "a\t\r\n", 'a ', "a\t"]) as $s) {
    call('quoted_printable_encode', [$s]);
    call('quoted_printable_decode', [$s]);
    call('convert_uuencode', [$s]);
    call('convert_uudecode', [$s]);
}
for ($i = 0; $i < 300; $i++) {
    $e = convert_uuencode(draw($bytes, mt_rand(1, 100)));
    $at = mt_rand(0, strlen($e) - 1);
    call('convert_uudecode', [mt_rand(0, 1) ? substr($e, 0, $at) : substr_replace($e, chr(mt_rand(0, 255)), $at, 1)]);
}
call('quoted_printable_encode', [new Rep($line . "\xff\xff\xff=", 2000)], true);
call('convert_uuencode', [$long], true);
call('convert_uudecode', [new Cat([new Rep(substr(convert_uuencode(str_repeat($line, 45)), 0, -2), 1000), "`\n"])], true);

$nl = ['a', 'b', ' ', "\r", "\n", "\r\n", "\n\r", '-', "\0"];
for ($i = 0; $i < 2000; $i++) {
    $s = draw($nl, mt_rand(0, 12));
    call('nl2br', [$s, (bool) mt_rand(0, 1)]);
}
$ww = ['a', 'b', 'c', ' ', ' ', '  ', "\n", '-', 'xx', "<br>", '|'];
for ($i = 0; $i < 4000; $i++) {
    $s = draw($ww, mt_rand(0, 25));
    $brk = pick(["\n", '|', '<br>', "\r\n", '-', 'ab', ' ', 'a']);
    call('wordwrap', [$s, pick([0, 1, 2, 3, 4, 5, 7, 10, 75, -1, -5]), $brk, (bool) mt_rand(0, 1)]);
}
foreach ([['', 5, "\n", false], ['abc', 5, '', false], ['abc', 0, "\n", true], ['abc', 0, "\n", false], ['a b c', 0, "\n", false], [$long, 75, "\n", false], [$long, 30, "<br/>\n", true]] as $a) call('wordwrap', $a, true);
for ($i = 0; $i < 1000; $i++) {
    $s = draw(['a', 'b', 'c', "\0", ' '], mt_rand(0, 20));
    call('chunk_split', [$s, pick([1, 2, 3, 5, 7, 20, 76, 0, -1, PHP_INT_MAX]), pick(["\r\n", '', '|', '<>'])]);
}
call('chunk_split', [$long, 76, "\r\n"], true);

$tr = ['a', 'b', 'c', 'ab', 'bc', 'abc', 'x', "\0", "\xff"];
for ($i = 0; $i < 3000; $i++) {
    $s = draw($tr, mt_rand(0, 12));
    if (mt_rand(0, 1)) {
        call('strtr', [$s, draw($tr, mt_rand(0, 4)), draw($tr, mt_rand(0, 4))]);
    } else {
        $pairs = [];
        for ($k = mt_rand(0, 4); $k > 0; $k--) $pairs[draw($tr, mt_rand(0, 3))] = draw($tr, mt_rand(0, 3));
        call('strtr', [$s, $pairs]);
    }
}
call('strtr', [$long, ['fox' => 'cat', 'o' => '0', 'the' => 'THE', 'lazy dog' => 'sleepy hound']], true);

$wc = ['a', 'b', 'Z', ' ', "'", '-', '1', '_', 'é', "\xe9", ',', '--', "''", '.'];
for ($i = 0; $i < 3000; $i++) {
    $s = draw($wc, mt_rand(0, 15));
    call('str_word_count', [$s, mt_rand(0, 2), pick([null, null, '', '1', '_', '0..9', 'é', "'", '-', '.', 'a..', '..z', 'z..a', '1..3_'])]);
}
call('str_word_count', ['a b', 3, null]);
call('str_word_count', ['a b', -1, null]);
call('str_word_count', [$long, 1, null], true);

$uc = ['a', 'b', 'z', ' ', "\t", "\n", "\r", "\v", "\f", '-', '_', '.', 'é', "\0", '1'];
for ($i = 0; $i < 3000; $i++) {
    $s = draw($uc, mt_rand(0, 15));
    call('ucwords', [$s, pick([" \t\r\n\f\v", '-', '', '_-', 'a', 'a..c', "\0", '..', 'b..', '-..-'])]);
}
call('ucwords', [$long, " \t\r\n\f\v"], true);

for ($i = 0; $i < 500; $i++) {
    $s = draw($bytes, mt_rand(0, 30));
    call('count_chars', [$s, mt_rand(0, 4)]);
}
call('count_chars', ['abc', 5]);
call('count_chars', ['abc', -1]);

$cs = array_merge(['\\', 'a', 'n', 't', 'x', '0', '7', '9', 'f', 'g', 'z', '\\x', '\\0', '\\'], $bytes);
for ($i = 0; $i < 3000; $i++) {
    $s = draw($cs, mt_rand(0, 16));
    call('stripcslashes', [$s]);
    call('addcslashes', [$s, pick(['', 'a', "\0..\37", "\0..\377", 'A..Z', 'z..a', '..', 'a..', "\n\t\\", '\\', "\x7f..\xff", 'a..b..c'])]);
    call('quotemeta', [$s]);
    call('strrev', [$s]);
}
foreach (['\\', '\\\\', '\\x', '\\xg', '\\x4', '\\x41', '\\x414', '\\101', '\\1010', '\\777', '\\8', '\\0', '\\00', '\\000', 'a\\', '\\a\\b\\f\\n\\r\\t\\v\\e'] as $s) call('stripcslashes', [$s]);
foreach ([['', ''], ['', 'a'], ['abc', ''], ['.\\+*?[^]$()', '']] as [$s, $l]) {
    call('addcslashes', [$s, $l]);
    call('quotemeta', [$s]);
    call('strrev', [$s]);
}
call('addcslashes', [$long, "\0..\37!@\177..\377"], true);
call('stripcslashes', [new Rep(addcslashes($line . "\x01\xff@", "\0..\37!@\177..\377"), 2000)], true);
call('quotemeta', [new Cat([$long, '.\\+*?[^]$()'])], true);
call('strrev', [$long], true);

// strip_tags, its allowed tags as a string and as an array.
$tags = ['<', '>', '<b>', '</b>', '<i>', '<br/>', '<br />', '<!--', '-->', '<?', '?>', '<?php',
    '<?xml', '<!', '<!DOCTYPE', '<!doctype', '"', "'", '\\', '(', ')', '-', '!', '?', 'a', 'b',
    'x', ' ', "\0", "\n", '/', '=', 'e', 'l', 'E', 'L', '<a href="x">', '</a>', '<p>', '<B>',
    '<scr', 'ipt>', '<<', '>>', '< ', '<1', '<-'];
$allowed = [null, '', '<b>', '<b><i>', '<B>', 'b', '<br>', '<p>', '<a>', '<a><b><i><br><p>',
    '<!-->', '<?>', '<b/>', '< b>', '<b', ['b'], ['b', 'I'], ['a', 'p'], ['br'], [], ['<b>'],
    ['b>'], ['!--']];
for ($i = 0; $i < 12000; $i++) {
    $s = draw($tags, mt_rand(0, 14));
    call('strip_tags', [$s, pick($allowed)]);
}
foreach ($odd as $s) call('strip_tags', [$s, null]);
call('strip_tags', [new Rep('<p class="x">a<b>b</b><!-- c --><?php d ?></p>', 3000), '<b>'], true);

// Every function on the odd strings: empty, NUL bytes, bytes past 127, long runs.
foreach ($odd as $s) {
    foreach ($odd as $t) {
        call('levenshtein', [$s, $t]);
        call('similar_text', [$s, $t]);
    }
    call('soundex', [$s]);
    call('metaphone', [$s, 0]);
    call('nl2br', [$s, true]);
    call('wordwrap', [$s, 3, "\n", true]);
    call('wordwrap', [$s, 3, "\0", false]);
    call('chunk_split', [$s, 3, "\0"]);
    call('strtr', [$s, "\0\x80a", "x\0\xff"]);
    call('strtr', [$s, ["\0" => 'z', "\xff" => '', 'aa' => "\0"]]);
    call('str_word_count', [$s, 2, "\0\x80..\xff"]);
    call('ucwords', [$s, "\0\x80"]);
    call('count_chars', [$s, 3]);
    call('addcslashes', [$s, "\0..\xff"]);
    call('stripcslashes', [$s]);
    call('quotemeta', [$s]);
    call('strrev', [$s]);
    call('htmlspecialchars', [$s, 3, 'ISO-8859-1', true]);
}
echo "end\n";
