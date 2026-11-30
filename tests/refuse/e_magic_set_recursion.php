<?php
class M { function __set($n, $v) { echo "[set $n]"; $this->$n = $v; } }
$m = new M;
$m->q = 1;
var_dump($m);
