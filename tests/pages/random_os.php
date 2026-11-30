<?php
// The unseeded draws, by their shape and range only: the operating system's, and the request's
// Mt19937 before anything seeds it.
$n = mt_rand();
var_dump(is_int($n), $n >= 0 && $n <= mt_getrandmax());
$n = rand(5, 9);
var_dump($n >= 5 && $n <= 9);
foreach ([1, 7, 16, 1000] as $len) {
    $b = random_bytes($len);
    var_dump(strlen($b) === $len);
}
foreach ([[0, 0], [1, 6], [-10, -5], [PHP_INT_MIN, PHP_INT_MAX], [PHP_INT_MAX, PHP_INT_MAX]] as [$min, $max]) {
    $i = random_int($min, $max);
    var_dump(is_int($i) && $i >= $min && $i <= $max);
}
$u = uniqid();
var_dump(strlen($u), hex_run($u) === 13);
$u = uniqid('pre_');
var_dump(strlen($u), str_starts_with($u, 'pre_'));
$u = uniqid('', true);
var_dump(strlen($u), hex_run($u) >= 13, $u[14] === '.', hex_run(substr($u, 15)) === 8 && is_numeric(substr($u, 15)));
mt_srand();
$n = mt_rand(1, 3);
var_dump($n >= 1 && $n <= 3);
mt_srand(null);
var_dump(mt_rand() <= 2147483647);
$a = [1, 2, 3];
shuffle($a);
sort($a);
echo implode(',', $a), "\n";
$s = str_shuffle('abc');
var_dump(strlen($s), count_chars_free($s));
function count_chars_free($s)
{
    $c = str_split_free($s);
    sort($c);
    return implode('', $c);
}
function str_split_free($s)
{
    $out = [];
    for ($i = 0; $i < strlen($s); $i++) {
        $out[] = $s[$i];
    }
    return $out;
}
var_dump(in_array(array_rand(['p' => 1, 'q' => 2]), ['p', 'q'], true));
foreach ([[0], [-3]] as [$len]) {
    try {
        random_bytes($len);
    } catch (ValueError $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
try {
    random_int(2, 1);
} catch (ValueError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    random_int(1);
} catch (ArgumentCountError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
function hex_run($s)
{
    $n = 0;
    while ($n < strlen($s) && str_contains('0123456789abcdef', $s[$n])) {
        $n++;
    }
    return $n;
}
