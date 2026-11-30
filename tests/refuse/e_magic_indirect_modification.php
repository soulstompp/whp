<?php
class M { private $d = []; function __get($n) { return $this->d[$n] ?? []; } function __set($n, $v) { $this->d[$n] = $v; } }
$m = new M;
$m->arr = [1];
$m->arr[] = 2; // refused here
echo count($m->arr), "\n";
