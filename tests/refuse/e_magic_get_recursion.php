<?php
class M { function __get($n) { echo "[get $n]"; return $this->$n; } }
var_dump((new M)->q);
echo "after\n";
