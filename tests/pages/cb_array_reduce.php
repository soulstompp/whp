<?php
echo "1: "; echo array_reduce([1, 2, 3], fn($c, $x) => $c + $x, 0), "\n";
echo "2: "; var_dump(array_reduce([1, 2, 3], fn($c, $x) => $c + $x));
echo "3: "; var_dump(array_reduce([], fn($c, $x) => $c + $x));
echo "4: "; var_dump(array_reduce([], fn($c, $x) => $c + $x, 'init'));
echo "5: "; echo array_reduce(['a', 'b', 'c'], fn($c, $x) => $c . $x, '>'), "\n";
echo "6: "; echo array_reduce(['k' => 1, 'j' => 2], fn($c, $x) => $c . $x, ''), "\n";
echo "7: "; echo json_encode(array_reduce([1, 2, 3], function ($c, $x) { $c[] = $x * $x; return $c; }, [])), "\n";
echo "8: "; echo array_reduce([1, 2], fn($c, $x) => $c * 10 + $x, 0), "\n";
echo "9: "; var_dump(array_reduce([1, 2], fn($c, $x) => null, 5));
echo "10: "; echo array_reduce([3, 1, 2], 'max', 0), "\n";
echo "11: "; echo array_reduce([1, 2, 3], fn($c, ...$r) => $c . count($r), ''), "\n";
