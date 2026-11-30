<?php
// Whp\take(): the first $n keys and values, the source never asked for one more, nor begun for none.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, filter, take};

function count_up(string $name) {
    echo "[$name begins]";
    for ($i = 1; ; $i++) {
        echo "[$name gives $i]";
        yield $i;
    }
}
function show(string $label, iterable $xs): void
{
    echo $label, ':';
    foreach ($xs as $k => $v) {
        echo ' ', var_export($k, true), '=>', var_export($v, true);
    }
    echo "\n";
}
show('1', [1, 2, 3, 4] |> take(2));
show('2', ['a' => 1, 'b' => 2] |> take(5));
show('3', ['a' => 1, 'b' => 2] |> take(2));
show('4', [1, 2] |> take(0));
show('5', [1, 2] |> take(-3));
show('6', count_up('u') |> take(3));
show('7', count_up('v') |> take(0));
show('8', count_up('w') |> take(1));
show('9', count_up('x') |> take(5) |> take(2));
show('10', count_up('y') |> filter(fn($x) => $x % 3 == 0) |> take(2));
show('11', count_up('z') |> map(fn($x) => $x * $x) |> take(3));
$first = take(1);
show('12', ['p', 'q'] |> $first);
show('13', ['r', 's'] |> $first);
$g = count_up('g') |> take(2);
echo "made\n";
var_dump($g->current());
echo "\n";
$g->next();
var_dump($g->valid(), $g->current());
echo "\n";
$g->next();
var_dump($g->valid(), $g->current(), $g->key());
var_dump(iterator_to_array(count_up('h') |> take(3), false));
