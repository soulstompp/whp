<?php
class ITR implements Iterator {
    private $i = 0;
    function __construct(public $n = 2, public $tag = "") {}
    function current(): mixed { echo "[cur$this->tag]"; return $this->i * 10; }
    function key(): mixed { echo "[key$this->tag]"; return $this->i; }
    function next(): void { echo "[next$this->tag]"; $this->i++; }
    function rewind(): void { echo "[rew$this->tag]"; $this->i = 0; }
    function valid(): bool { echo "[valid$this->tag]"; return $this->i < $this->n; }
}
echo "1: "; foreach (new ITR(3) as $k => $v) { echo "($k=$v)"; if ($k == 1) break; } echo "\n";
echo "2: "; foreach (new ITR(3) as $k => $v) { if ($k == 1) continue; echo "($k=$v)"; } echo "\n";
echo "3: "; foreach (new ITR(2, 'a') as $v) { foreach (new ITR(2, 'b') as $w) echo "($v,$w)"; } echo "\n";
echo "4: "; $it = new ITR(2); foreach ($it as $v) echo "($v)"; foreach ($it as $v) echo "($v)"; echo "\n";
echo "5: "; foreach (new ITR(0) as $v) echo "($v)"; echo "\n";
echo "6: "; $it = new ITR(2); foreach ($it as $v) { foreach ($it as $w) echo "($v,$w)"; } echo "\n";
class AG implements IteratorAggregate { function __construct(public $inner) {} function getIterator(): Traversable { echo "[getIt]"; return $this->inner; } }
echo "7: "; foreach (new AG(new ITR(2)) as $k => $v) echo "($k=$v)"; echo "\n";
echo "8: "; foreach (new AG(new AG(new ITR(1))) as $k => $v) echo "($k=$v)"; echo "\n";
class KI implements Iterator { private $i = 0; private $keys; function __construct() { $this->keys = [1.5, null, [1], new stdClass, true, "s"]; }
  function current(): mixed { return $this->i; } function key(): mixed { return $this->keys[$this->i]; } function next(): void { $this->i++; } function rewind(): void { $this->i = 0; } function valid(): bool { return $this->i < 6; } }
echo "10: "; foreach (new KI as $k => $v) echo gettype($k), ","; echo "\n";
echo "11: "; var_dump(iterator_to_array(new ITR(2)));
echo "12: "; var_dump(iterator_to_array(new ITR(2), false));
echo "13: "; var_dump(iterator_count(new ITR(3)));
echo "14: "; var_dump(iterator_to_array(new AG(new ITR(1))));
echo "15: "; var_dump(iterator_to_array([1, 'a' => 2]), iterator_count([1, 2]));
echo "16: "; class FF { static function f() { foreach (new ITR(2) as $v) { if ($v) return $v; } } } var_dump(FF::f());
echo "17: "; foreach (new ITR(2) as $k => $k) echo "($k)"; echo "\n";
