<?php
echo "6: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { $a = 5; } } unset($v); echo "|", var_export($a, true), "\n"; // refused here
