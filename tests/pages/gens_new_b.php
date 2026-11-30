<?php
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } }
function kv($g) { $o = []; foreach ($g as $k => $v) { $o[] = var_export($k, true) . "=>" . var_export($v, true); } return implode(" ", $o); }
echo "1: "; function f($a, $b) { return "$a+$b"; } function g1() { $x = f('p', yield 1); echo "[$x]"; $y = 'c' . (yield 2) . 'd'; echo "[$y]"; } $g = g1(); $g->current(); $g->send('S'); $g->send('T'); echo "\n";
echo "2: "; class K { public $v = 5; function gen() { yield $this->v; $this->v++; yield $this->v; } } $k = new K; echo kv($k->gen()), " ", $k->v, "\n";
echo "3: "; $mk = function ($n) { static $c = 0; $c++; for ($i = 0; $i < $n; $i++) yield $c * 10 + $i; }; echo kv($mk(2)), " ", kv($mk(3)), "\n";
echo "4: "; $m = 3; $a = fn($x) => yield $x * $m; echo kv($a(4)), "\n";
echo "5: "; function g5() { try { yield 1; } finally { echo "[f1]"; yield 2; echo "[f2]"; } } echo kv(g5()), "\n";
echo "6: "; function g6() { try { yield 1; return 'a'; } finally { return 'b'; } } $g = g6(); foreach ($g as $v) {} echo $g->getReturn(), "\n";
echo "7: "; function g7() { foreach ([1, 2, 3] as $x) { foreach (['a', 'b'] as $y) { yield "$x$y"; } } } echo implode(",", iterator_to_array(g7(), false)), "\n";
echo "8: "; function inner8() { try { $x = yield 1; echo "[in $x]"; yield 2; } catch (Exception $e) { echo "[caught ", $e->getMessage(), "]"; yield 9; } } function mid8() { $r = yield from inner8(); yield 'm'; } function out8() { yield from mid8(); } $g = out8(); echo $g->current(); echo $g->send('X'); echo $g->throw(new Exception('E')); $g->next(); echo $g->current(), "\n";
echo "9: "; function deep($n) { if ($n == 0) { yield 'leaf'; return 'r0'; } $r = yield from deep($n - 1); return $r . '.'; } $g = deep(2000); foreach ($g as $v) echo $v; echo " ", strlen($g->getReturn()), "\n";
echo "10: "; $gs = []; function one($i) { yield $i; yield $i + 1; } for ($i = 0; $i < 20000; $i++) { $g = one($i); $g->current(); $gs[] = $g; } $s = 0; foreach ($gs as $g) { $g->next(); $s += $g->current(); } echo $s, "\n"; unset($gs, $g);
echo "11: "; function g11() { $d = new D('d'); yield 1; yield 2; } foreach (g11() as $v) { echo $v; } echo "|\n";
echo "12: "; function g12() { yield 1; } $g = g12(); echo json_encode($g->valid()), json_encode($g->current()), $g->key(), "\n";
echo "13: "; function g13() { $x = yield; while ($x !== null) { echo "<$x>"; $x = yield; } return 'end'; } $g = g13(); $g->current(); $g->send(1); $g->send(2); $g->send(null); echo $g->getReturn(), "\n";
echo "14: "; function g14() { yield 'a' => 1; yield 'a' => 2; } var_dump(iterator_to_array(g14()));
echo "15: "; function g15() { return; yield; } $g = g15(); var_dump($g->valid(), $g->getReturn());
echo "16: "; $g = (function () { $s = yield 1; echo "[$s]"; })(); foreach ($g as $k => $v) echo "$k:$v"; echo "\n";
echo "17: "; function g17() { echo "[b]"; yield 1; } $g = g17(); $g->rewind(); $g->rewind(); echo $g->current(), "\n";
echo "18: "; function g18() { yield 1; yield 2; } $g = g18(); foreach ($g as $v) { echo $v; break; } foreach ($g as $v) { echo $v; } echo "\n";
echo "19: "; function gen19(array $a) { foreach ($a as $k => $v) { if ($v > 1) yield $k => $v; } } echo kv(gen19(['x' => 1, 'y' => 2, 'z' => 3])), "\n";
echo "20: "; function g20() { $a = [1, 2]; foreach ($a as &$v) { yield $v; $v *= 10; } unset($v); return $a; } $g = g20(); foreach ($g as $v) echo $v; echo json_encode($g->getReturn()), "\n";
echo "end\n";
