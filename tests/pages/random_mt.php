<?php
// The request's Mt19937 once seeded: its sequence, and how mt_rand and rand scale it to a range.
foreach ([0, 1, 42, -1, 4294967295, 4294967296, PHP_INT_MAX, PHP_INT_MIN, '7'] as $seed) {
    mt_srand($seed);
    echo $seed, ":";
    for ($i = 0; $i < 8; $i++) {
        echo " ", mt_rand();
    }
    echo "\n";
}
mt_srand(5);
for ($i = 0; $i < 700; $i++) {
    $last = mt_rand();
}
echo "the 700th: ", $last, "\n";
$ranges = [[0, 0], [0, 1], [1, 6], [0, 255], [0, 256], [-100, 100], [0, 2147483647], [0, 2147483648], [0, 4294967295], [0, 4294967296], [-2147483648, 2147483647], [0, PHP_INT_MAX], [PHP_INT_MIN, -1], [PHP_INT_MIN, PHP_INT_MAX], [PHP_INT_MAX - 1, PHP_INT_MAX], [1000000, 1000003]];
foreach ($ranges as [$min, $max]) {
    mt_srand(2024);
    echo "mt_rand(", $min, ", ", $max, "):";
    for ($i = 0; $i < 6; $i++) {
        echo " ", mt_rand($min, $max);
    }
    echo "\n";
}
mt_srand(9);
echo rand(), " ", rand(1, 10), " ", rand(10, 1), " ", rand(-5, -10), " ", rand(3, 3), "\n";
srand(9);
echo rand(), " ", mt_rand(1, 10), "\n";
mt_srand(11, MT_RAND_MT19937);
echo mt_rand(), "\n";
var_dump(mt_srand(11, 5), mt_rand(), srand(), getrandmax(), mt_getrandmax());
mt_srand(3);
$a = mt_rand(1, 100);
mt_srand(3);
var_dump($a === mt_rand(1, 100));
try {
    mt_rand(1);
} catch (ArgumentCountError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    mt_rand(1, 2, 3);
} catch (ArgumentCountError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    rand(1);
} catch (ArgumentCountError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    mt_rand(5, 1);
} catch (ValueError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    mt_srand('seed');
} catch (TypeError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    getrandmax(1);
} catch (ArgumentCountError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
