<?php
// Spreads of Traversable objects
class It implements Iterator {
    private $i = 0;
    function __construct(private array $k, private array $v) {}
    function current(): mixed { echo "c"; return $this->v[$this->i]; }
    function key(): mixed { echo "k"; return $this->k[$this->i]; }
    function next(): void { echo "n"; $this->i++; }
    function rewind(): void { echo "r"; $this->i = 0; }
    function valid(): bool { echo "v"; return $this->i < count($this->v); }
}
class Ag implements IteratorAggregate { function getIterator(): Iterator { return new It([0, 1], [5, 6]); } }
function g($a, $b = 7) { return [$a, $b]; }
function v(...$xs) { return $xs; }
var_dump(g(...new It([0, 1], [1, 2])));
var_dump(g(...new It(['b', 'a'], [1, 2])));
var_dump(v(...new It([5, 5], [1, 2])));
var_dump(g(...new Ag));
try { var_dump(g(...new It([1.5], [1]))); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { var_dump(v(...new It(['a', 0], [1, 2]))); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { var_dump(g(...new It(['z'], [1]))); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
var_dump(g(1, ...new It(['b'], [3])));
var_dump(v(...new It([], [])));
