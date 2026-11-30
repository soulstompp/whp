<?php
// Answers the census of the regex engine's Unicode tables (unicode.in, drawn by unicode.nu) on the
// oracle: one line of unicode.out for each line of unicode.in, PHP's answer to it (the line's first
// word where it asks nothing). whp's own test reads both back and runs every line on the engine.
//
// c CAT PATTERN CP...    each code point its own subject, in UTF-8: 1 where it matches, 0 where not
// b CAT PATTERN BYTE...  each byte its own subject, the same way
// B CAT PATTERN          each of the 256 bytes its own subject, the same way
// s CAT PATTERN SUBJ...  each subject (code points joined by .) matched by preg_match_all: each
//                        match's start and end in code points, joined by , (- for none)
// t CAT PATTERN SUBJ...  the same with each code point a byte
// pool CP...             the code points of the x lines, each written as one of 0-9a-zA-Z
// x CAT SEQ...           each sequence of the pool, after "n:" from its n-th code point, split by
//                        preg_match_all with /\X/u: the length of each cluster in code points
// k CAT PATTERN          1 where the pattern compiles, 0 where not
// g CAT CP...            two bits for each: whether it may start a group name, and continue one
// F is preg_match's false.

ini_set('pcre.backtrack_limit', '100000000');

function utf8(int $c): string {
    if ($c < 0x80) return chr($c);
    if ($c < 0x800) return chr(0xC0 | $c >> 6) . chr(0x80 | $c & 0x3F);
    if ($c < 0x10000) return chr(0xE0 | $c >> 12) . chr(0x80 | $c >> 6 & 0x3F) . chr(0x80 | $c & 0x3F);
    return chr(0xF0 | $c >> 18) . chr(0x80 | $c >> 12 & 0x3F) . chr(0x80 | $c >> 6 & 0x3F) . chr(0x80 | $c & 0x3F);
}

function unesc(string $v): string {
    return preg_replace_callback('/\\\\x([0-9a-f]{2})/', fn($m) => chr(hexdec($m[1])), substr($v, 1));
}

// The match spans of preg_match_all over a subject of code points, in code points.
function spans(string $re, array $cps, bool $utf, int $from = 0): string {
    $s = '';
    $index = [0 => 0];
    foreach ($cps as $i => $c) {
        $s .= $utf ? utf8($c) : chr($c);
        $index[strlen($s)] = $i + 1;
    }
    $r = @preg_match_all($re, $s, $m, PREG_OFFSET_CAPTURE, $from === 0 ? 0 : array_search($from, $index));
    if ($r === false) return 'F';
    if ($r === 0) return '-';
    $o = [];
    foreach ($m[0] as [$t, $at]) $o[] = $index[$at] . '-' . $index[$at + strlen($t)];
    return implode(',', $o);
}

$digits = '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ';
$pool = [];
foreach (file('unicode.in', FILE_IGNORE_NEW_LINES) as $line) {
    $f = explode(' ', $line);
    $answer = null;
    switch ($f[0]) {
        case 'c':
        case 'b':
            $re = unesc($f[2]);
            $bits = '';
            foreach (array_slice($f, 3) as $x) {
                $c = hexdec($x);
                $r = @preg_match($re, $f[0] === 'c' ? utf8($c) : chr($c));
                $bits .= $r === false ? 'F' : (string)$r;
            }
            $answer = $bits;
            break;
        case 'B':
            $re = unesc($f[2]);
            $bits = '';
            for ($b = 0; $b < 256; $b++) {
                $r = @preg_match($re, chr($b));
                $bits .= $r === false ? 'F' : (string)$r;
            }
            $answer = $bits;
            break;
        case 's':
        case 't':
            $re = unesc($f[2]);
            $o = [];
            foreach (array_slice($f, 3) as $subj) {
                $o[] = spans($re, array_map('hexdec', explode('.', $subj)), $f[0] === 's');
            }
            $answer = implode(' ', $o);
            break;
        case 'pool':
            $pool = array_map('hexdec', array_slice($f, 1));
            break;
        case 'x':
            $o = [];
            foreach (array_slice($f, 2) as $seq) {
                $from = 0;
                if (str_contains($seq, ':')) [$from, $seq] = explode(':', $seq);
                $cps = array_map(fn($ch) => $pool[strpos($digits, $ch)], str_split($seq));
                $sp = spans('/\X/u', $cps, true, (int)$from);
                $lens = '';
                foreach (explode(',', $sp) as $span) {
                    [$a, $b] = explode('-', $span);
                    $lens .= $b - $a;
                }
                $o[] = $lens;
            }
            $answer = implode(' ', $o);
            break;
        case 'k':
            $answer = @preg_match(unesc($f[2]), '') === false ? '0' : '1';
            break;
        case 'g':
            $bits = '';
            foreach (array_slice($f, 2) as $x) {
                $ch = utf8(hexdec($x));
                $bits .= @preg_match("/(?<{$ch}x>a)/u", 'a') === false ? '0' : '1';
                $bits .= @preg_match("/(?<x{$ch}>a)/u", 'a') === false ? '0' : '1';
            }
            $answer = $bits;
            break;
    }
    echo $answer ?? $f[0], "\n";
}
