<?php
class It implements Iterator { private $i = 0; function current(): mixed { if ($this->i == 1) throw new Exception("x"); return $this->i; } function key(): mixed { return $this->i; } function next(): void { $this->i++; } function rewind(): void { $this->i = 0; } function valid(): bool { return $this->i < 3; } }
try { iterator_to_array(new It, false); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
try { iterator_count(new It); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
class Ag implements IteratorAggregate { function getIterator(): Iterator { throw new Exception("ag"); } }
try { iterator_to_array(new Ag); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
