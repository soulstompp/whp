<?php
declare(strict_types=1);
// Under strict types the math functions take only their own types, an int for a float.
var_dump(sin(1), cos(0), log(8, 2), decbin(5), bindec('101'), fpow(2, 3), atan2(1, 1), is_nan(1));
foreach (['1', null, true, [], 1.5] as $v) {
    try {
        var_dump(sin($v));
    } catch (TypeError $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
foreach (['1', 1.5, true] as $v) {
    try {
        var_dump(dechex($v));
    } catch (TypeError $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
try {
    var_dump(bindec(101));
} catch (TypeError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    var_dump(base_convert('1', '2', 10));
} catch (TypeError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    var_dump(mt_rand('1', 2));
} catch (TypeError $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
var_dump(pow('2', 3), pow(2.5, '2'));
