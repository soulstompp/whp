<?php
// sprintf and printf: the argument count PHP checks once the whole format is read, and the
// formats it throws for, a width past its bound among them.
$cases = [
    ['%d %d', [1]],
    ['%d %d %s', []],
    ['%3$s', ['a', 'b']],
    ['%2$s %s %s', ['a']],
    ['%*d', [5]],
    ['%.*f', [2]],
    ['%1$*2$d', [7]],
    ['%99999999999d', [1]],
    ['%2147483647d', [1]],
    ['%.99999999999f', [1.5]],
    ['%0$s', ['a']],
    ['%2147483647$s', ['a']],
    ['%*d', ['5', 1]],
    ['%*d', [-1, 1]],
    ['%.*f', [-2, 1.5]],
    ['%.*d', [-1, 1]],
    ['%y', [1]],
    ['abc %', [1]],
    ['%5', [1]],
    ["%'", [1]],
    ['%d %y', []],
    ['%s %d', ['a']],
    ['%*.*f', [8, 3, 3.14159]],
    ['%1$s %1$\'#6s %2$-4d|', ['x', 9]],
];
foreach ($cases as [$f, $args]) {
    echo var_export($f, true), ' ', count($args), ': ';
    try {
        echo '[', call($f, $args), "]\n";
    } catch (\Throwable $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
try {
    printf('%d-%d', 1);
} catch (\Throwable $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
$n = printf("%05.1f|%-4s|%x\n", 2.25, 'ab', 255);
echo $n, "\n";

function call($f, $a) {
    switch (count($a)) {
        case 0: return sprintf($f);
        case 1: return sprintf($f, $a[0]);
        case 2: return sprintf($f, $a[0], $a[1]);
        default: return sprintf($f, $a[0], $a[1], $a[2]);
    }
}
