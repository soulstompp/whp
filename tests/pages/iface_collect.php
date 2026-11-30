<?php
class IT implements Iterator { private $i = 0; function current(): mixed { return $this->i; } function key(): mixed { return "k$this->i"; } function next(): void { $this->i++; } function rewind(): void { $this->i = 0; } function valid(): bool { return $this->i < 3; } }
class AG implements IteratorAggregate { function __construct(public $in) {} function getIterator(): Traversable { return $this->in; } }
var_dump(iterator_to_array(new AG(new AG(new IT))));
$s = 0; foreach (new IT as $v) { $s += $v; } echo $s, "\n";
echo implode(",", iterator_to_array(new IT, false)), "\n";
class T { function __toString(): string { return "t"; } }
