<?php
// Whp\filter(): each key and value whose callable says true, or without one each truthy value;
// truth as PHP reads it, keys kept.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, filter};

function show(string $label, iterable $xs): void
{
    echo $label, ':';
    foreach ($xs as $k => $v) {
        echo ' ', var_export($k, true), '=>', json_encode($v);
    }
    echo "\n";
}
show('1', [1, 2, 3, 4, 5, 6] |> filter(fn($x) => $x % 2 == 0));
show('2', ['a' => 1, 'b' => 0, 'c' => 2, 'd' => null, 'e' => '', 'f' => '0', 'g' => 'a'] |> filter());
show('3', [0, '0', '0.0', '', ' ', [], [0], 0.0, -0.0, 0.1, false, true, null] |> filter());
show('4', ['x' => 1, 'y' => 2] |> filter(null));
show('5', [1, 2, 3] |> filter(fn($x) => $x > 1 ? '0' : '1'));
show('6', [1, 2, 3] |> filter(fn($x) => $x > 1 ? '0.0' : 0));
show('7', [1, 2, 3] |> filter(fn($x) => $x == 2 ? [0] : []));
show('8', (function () { yield 'p' => 5; yield 'q' => -5; yield 'r' => 6; })() |> filter(fn($x) => $x > 0));
show('9', [1, 2, 3, 4] |> map(fn($x) => $x * 3) |> filter(fn($x) => $x % 2 == 1));
show('10', ['ab', 'abc', 'a'] |> filter(fn($s) => strlen($s) > 1) |> map('strrev'));
show('11', [5, 6] |> filter('is_int'));
show('12', [] |> filter());
var_dump(iterator_to_array(['a' => 1, 'b' => 0, 'c' => 2] |> filter()));
var_dump(iterator_to_array(['a' => 1, 'b' => 0, 'c' => 2] |> filter(), false));
var_dump(iterator_count(range(1, 20) |> filter(fn($x) => $x % 7 == 0)));
