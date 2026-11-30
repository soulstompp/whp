<?php
namespace D;

function count_up($n) {
    $sum = 0;
    for ($i = 0; $i < $n; $i++) {
        $sum += strlen("abc");
    }
    return $sum;
}

echo count_up(100000), "\n";
