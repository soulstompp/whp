<?php
echo "11: "; $x = 1; $a = [&$x]; function f1($arr) { $arr[0] = 2; } f1($a); echo $x, "\n";
echo "14: "; function f2() { $x = 1; $a = [&$x]; return $a; } $b = f2(); $c = $b; $c[0] = 2; echo $b[0], "\n";
