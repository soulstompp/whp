<?php
// The float functions over ordinary values and their edges, each answer as var_export writes it,
// the shortest digits that read back.
function e($y)
{
    return var_export($y, true) . " ";
}
$inputs = [0.0, -0.0, 0.5, -0.5, 1.0, -1.0, 2.0, 1e-300, 5e-324, -5e-324, 1e-10, 0.1, 3.0, 10.0, 100.0, 700.0, 710.0, -745.0, 1e300, M_PI, M_PI_2, -M_PI, INF, -INF, NAN, 2 ** 53, PHP_INT_MAX];
foreach ($inputs as $x) {
    echo var_export($x, true), "\n";
    echo "  sin cos tan: ", e(sin($x)), e(cos($x)), e(tan($x)), "\n";
    echo "  asin acos atan: ", e(asin($x)), e(acos($x)), e(atan($x)), "\n";
    echo "  sinh cosh tanh: ", e(sinh($x)), e(cosh($x)), e(tanh($x)), "\n";
    echo "  asinh acosh atanh: ", e(asinh($x)), e(acosh($x)), e(atanh($x)), "\n";
    echo "  exp expm1 log10 log1p: ", e(exp($x)), e(expm1($x)), e(log10($x)), e(log1p($x)), "\n";
    echo "  deg2rad rad2deg log: ", e(deg2rad($x)), e(rad2deg($x)), e(log($x)), "\n";
    echo "  is_nan is_infinite: ", e(is_nan($x)), e(is_infinite($x)), "\n";
}
foreach ([[1.0, 1.0], [-1.0, -0.0], [0.0, -0.0], [-0.0, -0.0], [1.0, 0.0], [INF, INF], [-INF, 1.0], [NAN, 1.0], [3, 4], [1e308, 1e308], [0.1, 0.2]] as [$y, $x]) {
    echo "atan2 hypot fpow ", e($y), e($x), ": ", e(atan2($y, $x)), e(hypot($y, $x)), e(fpow($y, $x)), "\n";
}
foreach ([[8, 2], [100, 10], [27, 3], [1, 1], [0, 2], [-1, 2], [2, 0.5], [INF, 2], [10, INF], [1000, 10.0], [5, 7]] as [$x, $b]) {
    echo "log ", $x, " ", $b, " => ", e(log($x, $b)), "\n";
}
var_dump(log(M_E), log(0), log(-1), log(1, M_E));
foreach ([0, 2.5, '3', '1e3', true, ' 4', '5 '] as $x) {
    var_dump(sin($x), is_nan($x));
}
try {
    log(1, 0);
} catch (ValueError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    log(1, -2.5);
} catch (ValueError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    acos("one");
} catch (TypeError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    atan2(1);
} catch (ArgumentCountError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    sin(1, 2);
} catch (ArgumentCountError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
echo sin(M_PI / 6), " ", cos(M_PI / 3), " ", exp(1), " ", log10(1000), " ", tanh(0.5), "\n";
