<?php
// `$s = $s . $t` in a loop, as long as `.=` would grow it, while other values hold the strings
// it made on the way.
$piece = str_repeat('This is a teststring.', 50);
$s = '';
$list = [];
for ($i = 1; $i <= 2000; $i++) {
    $s = $s . $piece;
    for ($j = 1; $j <= 10; $j++) {
        $list[] = 'test';
    }
}
echo strlen($s), ' ', count($list), ' ', md5($s), "\n";
$t = '';
$kept = [];
for ($i = 0; $i < 300; $i++) {
    $t = $t . chr(65 + $i % 26);
    if ($i % 100 == 0) {
        $kept[] = $t;
    }
}
echo strlen($t), ' ', implode(',', array_map('strlen', $kept)), ' ', $kept[1], "\n";
$u = 'ab';
$u = $u . $u;
$w = $u;
$u = $u . 'c';
$u = $u . 1.5 . true;
echo $u, ' ', $w, "\n";
function grow($n) {
    $x = '';
    for ($i = 0; $i < $n; $i++) {
        $x = $x . 'z';
    }
    return $x;
}
echo strlen(grow(5000)), "\n";
