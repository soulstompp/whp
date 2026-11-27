<?php declare(strict_types=1);
class SC { public int $n = 0; public static int $s = 0; function set($v) { $this->n = $v; } function setr(&$r, $v) { $r = $v; } }
function s_write(&$r, $v) { $r = $v; }
function s_prop($o, $v) { $o->n = $v; }
function s_inc(&$r) { $r++; }
function s_concat(&$r) { $r .= "1"; }
function s_sort(&$a) { sort($a); }
function s_mk(SC $o) { $r = &$o->n; return [&$r]; }
