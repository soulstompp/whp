<?php
// range() throws for 2^30 elements or more, before it makes room for any.
foreach ([[1, 2 ** 30, 1], [0, 2 ** 30 - 1, 1], [-2 ** 29, 2 ** 29 - 1, 1], [2 ** 30, 1, 1], [0, 2 ** 31 - 2, 2]] as [$s, $e, $step]) {
    try {
        echo count(range($s, $e, $step)), "\n";
    } catch (ValueError $x) {
        echo $x->getMessage(), "\n";
    }
}
