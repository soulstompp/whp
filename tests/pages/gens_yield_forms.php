<?php
function g() { $a = yield null ?? 5; var_dump($a); $b = yield -1; $c = yield 2 => 3 + 4; print yield 'p'; $d = (yield) . 'x'; var_dump($d); yield yield 7; }
$g = g(); foreach ($g as $k => $v) { var_dump($k, $v); }
