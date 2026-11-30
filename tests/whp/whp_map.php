<?php
// Whp\map(): each key with $f of its value, over arrays, generators, iterators and aggregates.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, filter, take};

function show(string $label, iterable $xs): void
{
    echo $label, ':';
    foreach ($xs as $k => $v) {
        echo ' ', var_export($k, true), '=>', var_export($v, true);
    }
    echo "\n";
}
function gen() { yield 'a' => 1; yield 5 => 2; yield 3; yield -1 => 4; }
class Pairs implements Iterator
{
    private int $i = 0;
    public function __construct(private array $keys, private array $values) {}
    public function rewind(): void { $this->i = 0; }
    public function valid(): bool { return $this->i < count($this->keys); }
    public function current(): mixed { return $this->values[$this->i]; }
    public function key(): mixed { return $this->keys[$this->i]; }
    public function next(): void { $this->i++; }
}
class Shelf implements IteratorAggregate
{
    public function getIterator(): Iterator { return new Pairs(['x', 'y'], [10, 20]); }
}
class Twice { public function __invoke($x) { return $x * 2; } public function half($x) { return $x / 2; } public static function neg($x) { return -$x; } }

show('1', [1, 2, 3] |> map(fn($x) => $x * $x));
show('2', ['a' => 'x', 'b' => 'y', 7 => 'z'] |> map('strtoupper'));
show('3', gen() |> map(fn($x) => $x + 100));
show('4', new Pairs([1.5, true, null], ['p', 'q', 'r']) |> map('strtoupper') |> map(fn($s) => "<$s>"));
show('5', new Shelf |> map(fn($x) => $x + 1));
show('6', [1, 2] |> map(new Twice));
show('7', [8, 6] |> map([new Twice, 'half']));
show('8', [3] |> map('Twice::neg'));
show('9', [3] |> map(['Twice', 'neg']));
show('10', [4] |> map(Twice::neg(...)));
show('11', [] |> map(fn($x) => $x));
show('12', [1, 2, 3] |> map(fn($x) => $x * 10) |> map(fn($x) => $x + 1));
$double = map(fn($x) => $x * 2);
show('13', [1, 2] |> $double);
show('14', [3, 4] |> $double);
show('15', $double([5]));
show('16', call_user_func($double, [6]));
var_dump(iterator_to_array(['k' => 1, 'j' => 2] |> map(fn($x) => $x * 3)));
var_dump(iterator_to_array(['k' => 1, 'j' => 2] |> map(fn($x) => $x * 3), false));
var_dump(iterator_to_array((function () { yield 1 => 'a'; yield 1 => 'b'; })() |> map('strtoupper')));
$m = [[1, 2], [3]] |> map('count');
var_dump($m instanceof Generator, $m instanceof Traversable, $m instanceof Iterator, get_class($m));
var_dump(is_callable(map('abs')), map('abs') instanceof Closure, gettype(map('abs')));
