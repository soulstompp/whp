<?php
// preg_quote, every byte and the delimiter; preg_grep, kept and inverted; and the error each
// call leaves for preg_last_error.
$all = '';
for ($i = 0; $i < 256; $i++) {
    $all .= chr($i);
}
$q = preg_quote($all);
for ($i = 0; $i < strlen($q); $i++) {
    echo ord($q[$i]), $i % 32 === 31 ? "\n" : ' ';
}
echo "\n";
echo json_encode([
    preg_quote('.\\+*?[^]$(){}=!<>|:-#/'),
    preg_quote('a/b#c', '/'),
    preg_quote('a/b#c', '#'),
    preg_quote("a\0b"),
    preg_quote("a\0b", "\0"),
    preg_quote(''),
    preg_quote('ab', 'ab'),
    preg_quote('a/b', '/x'),
    preg_quote('é'),
    preg_quote('x', null),
    preg_quote('ax', ''),
    preg_quote(str: 'a.b', delimiter: 'b'),
]), "\n";
foreach (['a.b*c', 'x/y', "tab\there", '(1+1)=2?', 'é.ü'] as $s) {
    $p = '/' . preg_quote($s, '/') . '/u';
    echo json_encode($s), ' ', preg_match($p, "<$s>", $m, PREG_OFFSET_CAPTURE), ' ', json_encode($m), "\n";
}

echo "-- preg_grep\n";
function show($label, $r) {
    echo $label, ': ', json_encode($r), ' | ', preg_last_error(), ' ', preg_last_error_msg(), "\n";
}
show('kept', preg_grep('/a/', ['x' => 'a', 3 => 'b', 'ca', 5]));
show('inverted', preg_grep('/a/', ['x' => 'a', 3 => 'b', 'ca', 5], PREG_GREP_INVERT));
show('other flags', preg_grep('/a/', ['a', 'b'], 2));
show('scalars', preg_grep('/1/', [1, 1.0, true, null, 1.5, '1', false]));
show('values kept', preg_grep('/^\d+$/', ['1', 2, '3x', 4.0]));
show('bad', preg_grep('/a/u', ['a', "a\xff", 'ba']));
show('bad inverted', preg_grep('/a/u', ['a', "a\xff", 'b'], PREG_GREP_INVERT));
preg_match('/a/u', "\xff");
show('empty resets', preg_grep('/a/', []));
$list = ['apple', 'banana', 'cherry'];
show('anchored', preg_grep('/^[ab]/', $list));
echo json_encode($list), "\n";

echo "-- preg_last_error\n";
preg_match('/a/u', "\xff");
echo preg_last_error(), ' ', preg_last_error_msg(), "\n";
preg_quote('a');
echo preg_last_error(), ' ', preg_last_error_msg(), "\n";
try {
    preg_match('/a/', 'a', $m, 3);
} catch (ValueError $e) {
}
echo preg_last_error(), ' ', preg_last_error_msg(), "\n";
preg_split('/a/', 'bab');
echo preg_last_error(), ' ', preg_last_error_msg(), "\n";
preg_match('/a/', 'a', $m, 0, 9);
echo preg_last_error(), ' ', preg_last_error_msg(), "\n";
echo PREG_NO_ERROR, PREG_INTERNAL_ERROR, PREG_BACKTRACK_LIMIT_ERROR, PREG_RECURSION_LIMIT_ERROR,
    PREG_BAD_UTF8_ERROR, PREG_BAD_UTF8_OFFSET_ERROR, PREG_JIT_STACKLIMIT_ERROR, "\n";
