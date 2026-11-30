<?php
function show($a) { echo json_encode($a), "\n"; }
class M { public $k = 3; static function twice($x) { return $x * 2; } function plus($x) { return $x + $this->k; } function __invoke($x) { return -$x; } }
echo "1: "; show(array_map('M::twice', [1, 2]));
echo "2: "; show(array_map([new M, 'plus'], [1, 2]));
echo "3: "; show(array_map(new M, [1, 2]));
echo "4: "; show(array_map(strtoupper(...), ['a' => 'x']));
echo "5: "; show(array_map((new M)->plus(...), [10]));
echo "6: "; show(array_map(fn($r) => array_map(fn($c) => $r * $c, [1, 2, 3]), [1, 2]));
echo "7: "; $a = ['x' => ['y' => ['z' => 1, 'w' => 2]], 'v' => 3]; array_walk_recursive($a, function (&$v, $k) { $v = "$k$v"; }); show($a);
echo "8: "; $x = 1; $a = [&$x, 2]; array_walk($a, function (&$v) { $v += 10; }); echo $x, " "; show($a);
echo "9: "; show(array_filter(['a' => 1, 'b' => 2, 'c' => 3], fn($v, $k) => $k != 'b' || $v > 5, ARRAY_FILTER_USE_BOTH));
echo "10: "; show(array_reduce([[1, 2], [3], []], fn($c, $x) => array_merge($c, $x), []));
function gen() { yield 'a' => 1; yield 'b' => 2; }
echo "11: "; show(array_map(fn($x) => $x * 3, iterator_to_array(gen())));
class Agg implements IteratorAggregate { function getIterator(): Iterator { return new ArrayIterator([1, 2, 3]); } }
echo "12: "; var_dump(iterator_count(gen()));
echo "13: "; $n = 0; $r = array_map(function ($x) use (&$n) { $n++; return $x . $n; }, ['p', 'q']); show($r); echo $n, "\n";
echo "14: "; $a = [3, 1, 2]; usort($a, M::class . '::twice' === 'M::twice' ? fn($x, $y) => $x <=> $y : null); show($a);
echo "15: "; show(array_map(fn($x) => $x, [1 => 'a', 0 => 'b']));
echo "16: "; $words = ['pear', 'fig', 'apple']; usort($words, fn($a, $b) => strlen($a) <=> strlen($b) ?: strcmp($a, $b)); show($words);
echo "17: "; $f = fn($x) => $x + 1; show(array_map($f, array_filter([1, 2, 3, 4], fn($v) => $v & 1)));
echo "18: "; show(preg_replace_callback('/\d+/', fn($m) => array_sum(array_map('intval', str_split($m[0]))), ['k' => 'x123'] === [] ? '' : 'a123b45'));
echo "19: "; $o = new M; $a = [1, 2]; array_walk($a, function (&$v, $k, $m) { $v = $m->plus($v); }, $o); show($a);
echo "20: "; show(array_map(null, ['x' => 1], ['y' => 2]));
