<?php
class P { public int $n = 0; }
$o = new P;
$r = &$o->n;
var_dump(str_replace("a", "b", "aa", $r)); // refused here
var_dump($o->n);
