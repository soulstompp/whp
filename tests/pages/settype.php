<?php
foreach ([["9", "integer"], ["9", "int"], ["1.5", "float"], ["1.5", "double"], [3, "string"], [0, "bool"], ["x", "boolean"], [5, "array"], [null, "array"], [5, "null"], [1.9, "int"], ["12abc", "int"], [true, "string"], [[1], "bool"], ["", "array"], [7, "INTEGER"]] as $p) {
  $v = $p[0]; $t = $p[1]; $r = settype($v, $t); echo $t, " => "; var_dump($v); var_dump($r);
}
