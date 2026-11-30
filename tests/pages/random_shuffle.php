<?php
// shuffle, str_shuffle and array_rand, each drawing from the request's Mt19937 once seeded.
mt_srand(1);
$a = upto(1, 10);
var_dump(shuffle($a));
echo implode(',', $a), "\n";
$k = ['x' => 1, 'y' => 2, 5 => 3, 9 => 4];
shuffle($k);
var_dump($k);
$e = [];
shuffle($e);
var_dump($e);
$one = ['only'];
shuffle($one);
var_dump($one);
$h = [1, 2, 3, 4, 5];
unset($h[1], $h[3]);
shuffle($h);
var_dump($h);
$r = [1, 2, 3];
$ref = &$r[1];
shuffle($r);
$ref = 'changed';
var_dump($r);
foreach ([7, 123, 99999] as $seed) {
    mt_srand($seed);
    echo str_shuffle('abcdefghij'), " ", str_shuffle(''), str_shuffle('z'), " ", bin2hex_free(str_shuffle("a\0b\xff")), "\n";
}
function bin2hex_free($s)
{
    $out = '';
    for ($i = 0; $i < strlen($s); $i++) {
        $out .= ord($s[$i]) . '.';
    }
    return $out;
}
mt_srand(8);
$assoc = ['a' => 1, 'b' => 2, 'c' => 3, 'd' => 4, 'e' => 5, 7 => 6];
for ($i = 0; $i < 5; $i++) {
    var_dump(array_rand($assoc));
}
foreach ([1, 2, 3, 4, 5, 6] as $num) {
    mt_srand(8);
    echo "array_rand(", $num, "): ", implode(',', (array)array_rand($assoc, $num)), "\n";
}
mt_srand(8);
$big = upto(0, 99);
echo implode(',', array_rand($big, 10)), "\n";
echo implode(',', array_rand($big, 95)), "\n";
var_dump(array_rand([5 => 'x']));
foreach ([[[], 1], [[1, 2], 0], [[1, 2], 3], [[1, 2], -1]] as [$arr, $num]) {
    try {
        array_rand($arr, $num);
    } catch (ValueError $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
try {
    shuffle();
} catch (ArgumentCountError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    str_shuffle([]);
} catch (TypeError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
function upto($from, $to)
{
    $out = [];
    for ($i = $from; $i <= $to; $i++) {
        $out[] = $i;
    }
    return $out;
}
