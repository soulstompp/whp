<?php
echo "start ", memory_get_usage(), "\n"; // refused here
function flat($n) {
    global $at;
    if ($n > 0) {
        flat($n - 1);
    } else {
        $at = memory_get_usage();
    }
}
function busy($n, $x, $y) {
    global $at;
    $a = $x + $y * 2;
    $b = $a . "-" . $x;
    $c = [$a, $b, strlen($b)];
    if ($n > 0) {
        busy($n - 1, $a % 7, $y);
    } else {
        $at = memory_get_usage();
    }
}
function counted() {
    static $n = 50000;
    global $at;
    if (--$n) {
        counted();
    } else {
        $at = memory_get_usage();
    }
}
flat(1000);
echo "flat 1000 ", $at, "\n";
flat(30000);
echo "flat 30000 ", $at, "\n";
busy(20000, 1, 2);
echo "busy 20000 ", $at, "\n";
counted();
echo "counted 50000 ", $at, "\n";
echo "after ", memory_get_usage(), "\n";
echo "peak ", memory_get_peak_usage(), "\n";
