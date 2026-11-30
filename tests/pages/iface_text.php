<?php
class TS { function __construct(public $v) {} function __toString(): string { echo "[ts$this->v]"; return "<$this->v>"; } }
$a = new TS(1); $b = new TS(2);
echo "1: ", $a, "\n";
echo "2: " . $a . $b . "\n";
echo "3: {$a} and $b\n";
$s = (string) $a; echo "4: $s\n";
echo "5: ", strval($b), strlen($a), "\n";
print $a; print "\n";
echo "6: ", $a instanceof Stringable ? "y" : "n", "\n";
class U { function __toString() { return "u"; } }
echo "7: ", new U, "\n";
$x = "pre" . new U . "post"; echo "8: $x\n";
class D { function __construct(public $n) {} function __destruct() { echo "[d$this->n]"; } }
class IT implements Iterator { private $i = 0; function __construct(public $d) {} function current(): mixed { return $this->i; } function key(): mixed { return $this->i; } function next(): void { $this->i++; } function rewind(): void { $this->i = 0; } function valid(): bool { return $this->i < 2; } function __destruct() { echo "[itd]"; } }
echo "9: "; foreach (new IT(new D(1)) as $v) echo "($v)"; echo "|after\n";
class AG implements IteratorAggregate { function getIterator(): Iterator { echo "[g]"; return new IT(0); } function __destruct() { echo "[agd]"; } }
echo "10: "; foreach (new AG as $v) echo "($v)"; echo "|after\n";
class CC implements Countable { function count(): int { return 3; } function __destruct() { echo "[ccd]"; } }
echo "11: ", count(new CC), "|after\n";
class AA implements ArrayAccess { function offsetExists($o): bool { return true; } function offsetGet($o): mixed { return "g$o"; } function offsetSet($o, $v): void {} function offsetUnset($o): void {} function __destruct() { echo "[aad]"; } }
echo "12: ", (new AA)['x'], "|after\n";
echo "13: ", isset((new AA)['x']) ? "y" : "n", "|after\n";
echo "14: "; $r = iterator_to_array(new AG); echo count($r), "|after\n";
echo "15: "; foreach (new IT(0) as $k => $v) { if ($k) break; echo "($v)"; } echo "|after\n";
echo "16: ", "x" . $a, "\n";
