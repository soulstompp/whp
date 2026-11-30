<?php
class Coll implements IteratorAggregate { private $items = ['a' => 1, 'b' => 2]; public function getIterator(): Iterator { foreach ($this->items as $k => $v) yield $k => $v * 10; } }
foreach (new Coll as $k => $v) echo "$k=$v ";
echo "\n", implode(",", iterator_to_array(new Coll)), "\n";
function outer() { yield from new Coll; yield 'z' => 0; }
foreach (outer() as $k => $v) echo "$k=$v ";
echo "\n";
function counter() { $i = 0; while (true) { $cmd = yield $i; if ($cmd === 'stop') return $i; $i++; } }
$c = counter(); foreach (range(1, 3) as $_) $c->next(); echo $c->current(), " ", $c->send('stop'), " ", $c->getReturn(), "\n";
