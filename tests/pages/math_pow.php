<?php
// pow() as ** computes it, and fpow() in floats.
foreach ([[2, 10], [2, 62], [2, 63], [2, 64], [-2, 63], [-3, 3], [3, -2], [2, 0.5], [-8, 1 / 3], [0, 0], [0, 2], [10, -1], [1.5, 2], [PHP_INT_MAX, 2], [-1, PHP_INT_MAX], [7, 0], ['3', '2'], ['1.5', 2], [true, 3], [null, 2], [2, null], ['2', '0.5'], [INF, 0], [NAN, 0], [1, NAN], [-2, -3], [3, 40], [3, 39]] as [$x, $y]) {
    var_dump(pow($x, $y));
}
foreach ([[0, -1], [0.0, -0.5], [-0.0, -1], [2, -1074], [2, 1024], [-8, 1 / 3], [INF, -1], [-INF, 3], [-0.0, 3], [0.5, INF]] as [$x, $y]) {
    var_dump(fpow($x, $y));
}
foreach ([[[], 2], [2, []], ['a', 2], [2, 'b'], [new stdClass, 1]] as [$x, $y]) {
    try {
        pow($x, $y);
    } catch (TypeError $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
try {
    fpow('x', 1);
} catch (TypeError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
var_dump(pow(2, 3) === 2 ** 3, pow(2.0, 3), fpow(2, 3), hypot(3, 4), deg2rad(180), rad2deg(M_PI));
