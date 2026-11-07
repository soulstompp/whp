<?php
$a = []; $a[2.0] = 'two'; $a[-0.0] = 'zero'; $a["1.5"] = 's'; $a[true] = 't';
var_dump($a);
$b = [2.0 => 'x', 3.0 => 'y']; var_dump($b);
var_dump(isset($a[2.0]), $a[2.0]);
