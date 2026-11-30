<?php
// Floats as each printer writes them under the request's precision and serialize_precision.
$xs = [1/3, 0.1 + 0.2, M_PI, 1e15/7, 10005.0, 10015.0, 1000.5, 99995.0, 0.00012345, 0.000012345, 1.5, -2.5, 100.0, 1e14, 1e15, 1e16, 1e17, 1e22, 0.1, 5e-324, 1.7976931348623157e308, 100000000000005.0, -0.0];
foreach ($xs as $x) {
    echo $x, " | ", strval($x), " | ", var_export($x, true), " | ", json_encode($x), " | ";
    var_dump($x);
}
printf("%s %s\n", 1/3, 2/3);
echo implode(",", [1/3, 0.5]), "\n";
print_r([1/3]);
echo "\n";
var_dump((1/3) <=> "0.333!", "x$xs[0]");
