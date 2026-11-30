<?php
// Numbers in bases: read from a string, written from an int, and converted between bases.
foreach (['0', '1', '1010', ' 1010 ', "\t\n1111\r", '0b101', '0B11', '', '11111111111111111111111111111111111111111111111111111111111111', '111111111111111111111111111111111111111111111111111111111111111', '1111111111111111111111111111111111111111111111111111111111111111', str_repeat('1', 80)] as $s) {
    var_dump(bindec($s));
}
foreach (['ff', 'FF', '0xff', '0Xff', '7fffffffffffffff', '8000000000000000', 'ffffffffffffffffffff', 'aBcD', ' 1f '] as $s) {
    var_dump(hexdec($s));
}
foreach (['777', '0o17', '0O7', '777777777777777777777', '1777777777777777777777', '2000000000000000000000'] as $s) {
    var_dump(octdec($s));
}
foreach ([0, 1, 255, -1, -256, PHP_INT_MAX, PHP_INT_MIN, 1 << 40] as $n) {
    echo $n, " ", decbin($n), " ", dechex($n), " ", decoct($n), "\n";
}
var_dump(dechex('255'), decbin(true), decoct(8.0));
foreach ([['ff', 16, 2], ['1010', 2, 36], ['zz', 36, 10], ['ZZ', 36, 16], ['0', 10, 2], ['18446744073709551615', 10, 16], ['18446744073709551616', 10, 16], ['99999999999999999999999', 10, 36], [' 42 ', 10, 3], ['0x1f', 16, 10], ['0b11', 2, 10], ['0o17', 8, 10], ['', 10, 2]] as [$s, $from, $to]) {
    var_dump(base_convert($s, $from, $to));
}
foreach ([[1, 10], [37, 10], [10, 1], [10, 37], [0, 0]] as [$from, $to]) {
    try {
        base_convert('1', $from, $to);
    } catch (ValueError $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
try {
    base_convert(str_repeat('z', 400), 36, 2);
} catch (ValueError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    decbin('x');
} catch (TypeError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    bindec([]);
} catch (TypeError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
