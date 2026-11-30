<?php
function deep($n, $x) { if ($n == 0) { usleep(1000); return $x * 2; } return deep($n - 1, $x); }
echo "1: ", implode(",", array_map(fn($x) => deep(200, $x), [1, 2, 3])), "\n";
echo "2: ", json_encode(array_filter([1, 2, 3, 4], function ($v) { usleep(500); return $v % 2 == 0; })), "\n";
echo "3: ", array_reduce([1, 2, 3], function ($c, $x) { usleep(500); return $c + deep(10, $x); }, 0), "\n";
echo "4: "; $a = ['a' => 1, 'b' => 2]; array_walk($a, function (&$v, $k) { usleep(500); $v = "$k=$v"; }); echo json_encode($a), "\n";
echo "5: ", preg_replace_callback('/\d/', function ($m) { usleep(500); return $m[0] + 1; }, 'a1b2c3'), "\n";
echo "6: ", implode(",", array_map(fn($x) => implode("", array_map(fn($y) => deep(5, $y), [$x, $x])), [1, 2])), "\n";
function g() { foreach ([1, 2] as $v) { usleep(500); yield $v; } }
echo "7: ", implode(",", array_map(fn($x) => array_sum(iterator_to_array(g())) + $x, [10, 20])), "\n";
echo "8: ", implode(",", array_map('usleep', [100, 200]) + [9]), "\n";
register_shutdown_function(function ($n) { usleep(1000); echo "9: shutdown ", deep(50, $n), "\n"; }, 21);
foreach ([1, 2] as $i) { echo "10: ", implode(",", array_map(function ($x) use ($i) { usleep(200); return $x + $i; }, [1, 2])), "\n"; }
