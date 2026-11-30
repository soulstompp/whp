<?php
class M { function __set($n, $v) { echo "[set $n]"; $this->$n = $v; } } // refused here
$m = new M;
$m->q = 1;
var_dump($m);
