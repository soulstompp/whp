<?php
class M { public $data = []; function __get($n) { return $this->data; } }
$m = new M;
$r = &$m->x; // refused here
echo "after\n";
