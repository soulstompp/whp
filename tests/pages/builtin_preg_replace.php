<?php
// preg_replace and preg_filter: references in the replacement, limits and counts, arrays on
// every side, empty matches, and subjects PHP's PCRE does not take.
function show($label, $r, $c = 'none') {
    echo $label, ': ', json_encode($r), ' | ', json_encode($c), ' ', preg_last_error(), "\n";
}

$reps = ['$0|$1|$2|${1}x|\1|\2|$3|${3}|$10|${10}|\10', '$$1', '\$1', '\\\\$1', '\x', '\\\\',
    '\\\\\\\\', '\\', 'a\\', '$', '$a', '${', '${1', '${1}', '${}', '${x}', '$1$', '\${1}',
    '\\\\${1}', '$\\1', '\\$', '\\{', '${12}', '${012}', '${0}', '$00', '\\00', '\\012', '$1}',
    '{$1}', '${ 1}', '${1 }', '$-1', '\\-1', "\\\n", '$$', '\\\\\\1', "\$1\0x", '${99}', '\\99',
    '$9', '\\9', '${n}', '$n', '\k<n>'];
foreach ($reps as $rep) {
    show(json_encode($rep), preg_replace('/(?<n>b)/', $rep, 'abc'));
}
$twelve = '/(1)(2)(3)(4)(5)(6)(7)(8)(9)(0)(x)(y)/';
foreach (['$12', '$13', '\\12', '\\13', '${12}', '${13}', '$123', '\\123', '$1x', '$10'] as $rep) {
    show(json_encode($rep), preg_replace($twelve, $rep, '1234567890xy'));
}

echo "-- limits and counts\n";
show('all', preg_replace('/(a)(b)?/', '[$0|$1|$2]', 'ab a', -1, $c), $c);
show('2', preg_replace('/a/', 'x', 'aaaa', 2, $c), $c);
show('0', preg_replace('/a/', 'x', 'aaaa', 0, $c), $c);
show('-5', preg_replace('/a/', 'x', 'aaaa', -5, $c), $c);
show('unset', preg_replace('/(a)|b/', '[$1]', 'ab'));
show('mark', preg_replace('/(*MARK:m)a/', '<$0>', 'a'));
show('K', preg_replace('/a\Kb/', 'X', 'abab'));
show('int replacement', preg_replace('/1/', 2, 'a1'));
show('named limit', preg_replace(subject: 'aaa', pattern: '/a/', replacement: 'b', limit: 1));

echo "-- arrays\n";
show('pairs', preg_replace(['/a/', '/b/'], ['b', 'c'], 'ab', -1, $c), $c);
show('short', preg_replace(['/a/', '/b/'], ['x'], 'ab', -1, $c), $c);
show('one replacement', preg_replace(['/a/', '/b/'], 'y', 'ab', -1, $c), $c);
show('by order', preg_replace(['k' => '/a/', 'j' => '/b/'], ['j' => 'J', 'k' => 'K'], 'ab'));
show('subjects', preg_replace('/a/', 'x', ['k' => 'a', 5 => 'b', 'ca'], -1, $c), $c);
show('scalars', preg_replace('/1/', 'x', [12, 1.5, true, null, false, -1]));
show('no subjects', preg_replace('/a/', 'x', [], -1, $c), $c);
show('no patterns', preg_replace([], 'x', 'abc', -1, $c), $c);
show('none at all', preg_replace([], [], ['a', 'b'], -1, $c), $c);
show('limit each', preg_replace(['/a/', '/b/'], 'x', ['ab', 'bb'], 1, $c), $c);
show('replacement elements', preg_replace(['/a/', '/b/'], [1, null], 'ab'));
show('pattern keys', preg_replace([1 => '/a/'], 'x', 'a'));
try {
    preg_replace('/a/', ['x'], 'a', -1, $c);
} catch (TypeError $e) {
    echo get_class($e), ': ', $e->getMessage(), ' ', json_encode($c), "\n";
}
try {
    preg_filter('/a/', ['x'], 'a');
} catch (TypeError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}

echo "-- empty matches\n";
show('x*', preg_replace('/x*/', '-', 'abc', -1, $c), $c);
show('x* u', preg_replace('/x*/u', '-', 'éb', -1, $c), $c);
show('//', preg_replace('//', '-', 'ab'));
show('crlf', preg_replace('/(*CRLF)x*/', '-', "a\r\nb"));
show('anycrlf', preg_replace('/(*ANYCRLF)$/m', '-', "a\r\nb"));

echo "-- errors\n";
show('bad', preg_replace('/a/u', 'x', "a\xff", -1, $c), $c);
show('bad element', preg_replace('/a/u', 'x', ['a', "a\xff", 'ab'], -1, $c), $c);
show('bad second pattern', preg_replace(['/a/', '/b/u'], 'x', "ab\xff", -1, $c), $c);
preg_match('/a/u', "\xff");
show('limit 0 resets', ord(preg_replace('/a/u', 'x', "\xff", 0)));
preg_match('/a/u', "\xff");
show('no subjects keep', preg_replace('/a/', 'x', []));
preg_match('/a/u', "\xff");
show('no patterns keep', preg_replace([], 'x', 'a'));

echo "-- preg_filter\n";
show('array', preg_filter('/a/', 'x', ['a', 'b', 'k' => 'ca'], -1, $c), $c);
show('string none', preg_filter('/a/', 'x', 'b', -1, $c), $c);
show('string', preg_filter('/a/', 'x', 'a', -1, $c), $c);
show('none', preg_filter('/z/', 'x', ['a'], -1, $c), $c);
show('patterns', preg_filter(['/a/', '/b/'], ['x', 'y'], ['a', 'b', 'c', 'ab'], -1, $c), $c);
show('bad', preg_filter('/a/u', 'x', ['a', "a\xff", 'b'], -1, $c), $c);
