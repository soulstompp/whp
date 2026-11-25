<?php
class It implements Iterator { private $i = 0; function current(): mixed { if ($this->i == 2) throw new Exception("cur"); return $this->i; } function key(): mixed { return $this->i; } function next(): void { $this->i++; } function rewind(): void { $this->i = 0; } function valid(): bool { return $this->i < 5; } }
try { foreach (new It as $k => $v) { echo "$k=$v "; } } catch (Exception $e) { echo "1: ", $e->getMessage(), "\n"; }
class AA implements ArrayAccess { function offsetGet($k): mixed { if ($k == 'bad') throw new Exception("og"); return $k; } function offsetExists($k): bool { if ($k == 'x') throw new Exception("oe"); return true; } function offsetSet($k, $v): void { throw new Exception("os"); } function offsetUnset($k): void {} }
$a = new AA;
try { $r = [1, $a['ok'], $a['bad'], 4]; } catch (Exception $e) { echo "2: ", $e->getMessage(), isset($r) ? " set" : " unset", "\n"; }
try { $a['k'] = 5; } catch (Exception $e) { echo "3: ", $e->getMessage(), "\n"; }
try { echo isset($a['x']) ? "y" : "n"; } catch (Exception $e) { echo "4: ", $e->getMessage(), "\n"; }
try { $q = $a['bad'] ?? 'dflt'; } catch (Exception $e) { echo "5: ", $e->getMessage(), "\n"; }
class G { function __get($n) { throw new Exception("get-$n"); } function __set($n, $v) { throw new Exception("set-$n"); } }
$g = new G;
try { echo "pre ", $g->foo, " post"; } catch (Exception $e) { echo "6: ", $e->getMessage(), "\n"; }
try { $g->bar = 1; } catch (Exception $e) { echo "7: ", $e->getMessage(), "\n"; }
class Cl { function __clone() { throw new Exception("clone"); } }
try { $c = clone new Cl; } catch (Exception $e) { echo "8: ", $e->getMessage(), "\n"; }
class Dbg { function __debugInfo() { throw new Exception("dbg"); } }

function args($a, $b, $c) { return "$a$b$c"; }
function thr() { throw new Exception("arg"); }
try { echo args(1, thr(), 3); } catch (Exception $e) { echo "10: ", $e->getMessage(), "\n"; }
function refs(&$x, $y) { }
$v = 1;
try { refs($v, thr()); } catch (Exception $e) { echo "11: ", $e->getMessage(), "\n"; }
try { [$p, $q] = [1, thr()]; } catch (Exception $e) { echo "12: ", $e->getMessage(), "\n"; }
class Str { function __toString(): string { throw new Exception("tostr"); } }
try { echo strlen(new Str); } catch (Exception $e) { echo "13: ", $e->getMessage(), "\n"; }
try { $s = "a{$g->zz}b"; } catch (Exception $e) { echo "14: ", $e->getMessage(), "\n"; }
class Cnt implements Countable { function count(): int { throw new Exception("cnt"); } }
try { echo count(new Cnt); } catch (Exception $e) { echo "15: ", $e->getMessage(), "\n"; }
class Agg implements IteratorAggregate { function getIterator(): Iterator { throw new Exception("agg"); } }
try { foreach (new Agg as $x) {} } catch (Exception $e) { echo "16: ", $e->getMessage(), "\n"; }
try { echo implode(",", [1, new Str]); } catch (Exception $e) { echo "17: ", $e->getMessage(), "\n"; }
echo "end\n";
