<?php $a = [1, 2]; echo "a\n"; array_walk($a, function (&$v, $k, &$acc) { $acc .= $v; }, $tmp); var_dump($tmp ?? 'unset'); // refused here
