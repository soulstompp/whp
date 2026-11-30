<?php
// preg_match_all: both orders, with offsets and nulls, names, marks, empty matches, offsets and
// the errors a call leaves.
function show($label, $r, $m) {
    echo $label, ': ';
    var_dump($r);
    echo json_encode($m), ' | ', preg_last_error(), ' ', preg_last_error_msg(), "\n";
}

$p = '/(a)(b)?(c)?/';
show('pattern', preg_match_all($p, 'xa ab abc', $m), $m);
show('pattern 1', preg_match_all($p, 'xa ab abc', $m, PREG_PATTERN_ORDER), $m);
show('set', preg_match_all($p, 'xa ab abc', $m, PREG_SET_ORDER), $m);
show('pattern offsets', preg_match_all($p, 'xa ab', $m, PREG_OFFSET_CAPTURE), $m);
show('set offsets', preg_match_all($p, 'xa ab', $m, PREG_SET_ORDER | PREG_OFFSET_CAPTURE), $m);
show('pattern nulls', preg_match_all($p, 'xa ab', $m, PREG_UNMATCHED_AS_NULL), $m);
show('set nulls', preg_match_all($p, 'xa ab', $m, PREG_SET_ORDER | PREG_UNMATCHED_AS_NULL), $m);
show('set both', preg_match_all($p, 'ab', $m, PREG_SET_ORDER | PREG_UNMATCHED_AS_NULL | PREG_OFFSET_CAPTURE), $m);
show('none pattern', preg_match_all('/z(a)/', 'xa', $m), $m);
show('none set', preg_match_all('/z(a)/', 'xa', $m, PREG_SET_ORDER), $m);
show('count only', preg_match_all('/a/', 'xa ab'), null);

echo "-- names\n";
$n = '/(?<p>a)(?<q>b)?/';
show('pattern', preg_match_all($n, 'xa ab', $m), $m);
show('set', preg_match_all($n, 'xa ab', $m, PREG_SET_ORDER), $m);
show('pattern nulls', preg_match_all($n, 'xa ab', $m, PREG_UNMATCHED_AS_NULL), $m);
show('none', preg_match_all('/(?<n>z)/', 'aba', $m), $m);
show('J pattern', preg_match_all('/(?<n>a)|(?<n>b)/J', 'ab', $m), $m);
show('J set', preg_match_all('/(?<n>a)|(?<n>b)/J', 'ab', $m, PREG_SET_ORDER), $m);
show('alternation set', preg_match_all('/(a)|(b)/', 'ab', $m, PREG_SET_ORDER | PREG_OFFSET_CAPTURE), $m);
show('alternation pattern', preg_match_all('/(a)|(b)/', 'ab', $m, PREG_OFFSET_CAPTURE), $m);

echo "-- marks\n";
show('pattern', preg_match_all('/(*MARK:m)a|(*MARK:n)b/', 'ab', $m), $m);
show('pattern some', preg_match_all('/a|(*MARK:n)b/', 'abab', $m), $m);
show('pattern offsets', preg_match_all('/a|(*MARK:n)b/', 'abab', $m, PREG_OFFSET_CAPTURE), $m);
show('set', preg_match_all('/(*MARK:m)a|(*MARK:n)b/', 'ab', $m, PREG_SET_ORDER), $m);
show('set some', preg_match_all('/a|(*MARK:n)b/', 'abz', $m, PREG_SET_ORDER), $m);

echo "-- empty matches\n";
show('x*', preg_match_all('/x*/', 'axb', $m, PREG_OFFSET_CAPTURE), $m);
show('x* u', preg_match_all('/x*/u', 'éxb', $m, PREG_OFFSET_CAPTURE), $m);
show('lookahead', preg_match_all('/(?=b)/', 'abab', $m, PREG_OFFSET_CAPTURE), $m);
show('a\K', preg_match_all('/a\K/', 'aa', $m, PREG_OFFSET_CAPTURE), $m);
show('crlf', preg_match_all('/(*CRLF)x*/', "a\r\nb", $m, PREG_OFFSET_CAPTURE), $m);
show('empty subject', preg_match_all('/a*/', '', $m), $m);

echo "-- offsets and errors\n";
show('1', preg_match_all('/a/', 'aaa', $m, 0, 1), $m);
show('-1', preg_match_all('/(a)/', 'aba', $m, PREG_PATTERN_ORDER, -1), $m);
show('past', preg_match_all('/(a)/', 'a', $m, PREG_PATTERN_ORDER, 5), $m);
show('bad', preg_match_all('/a/u', "\xff", $m), $m);
show('bad set', preg_match_all('/a/u', "\xff", $m, PREG_SET_ORDER), $m);
show('bad offset', preg_match_all('/(a)(?<x>b)/u', 'é', $m, PREG_PATTERN_ORDER, 1), $m);
foreach ([3, 4, 128, -1, 258, 514, 1024] as $f) {
    try {
        show("flags $f", preg_match_all('/a/', 'aa', $m, $f), $m);
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
try {
    preg_match_all('/a/', 'a', $m, 0, PHP_INT_MIN);
} catch (ValueError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
