<?php
class CC { public int $n = 0; public float $f = 0.0; function set($v) { $this->n = $v; } }
function c_write(&$r, $v) { $r = $v; }
function c_prop($o, $v) { $o->n = $v; }
