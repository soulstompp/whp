<?php
class T { function __construct(public $s) {} function __toString(): string { echo "[c$this->s]"; return $this->s; } }
$t = new T("b");
var_dump($t == "b", "b" == $t, $t != "a", $t < "c", "a" < $t, $t <=> "b", $t === "b");
switch ("b") { case $t: echo "matched\n"; break; default: echo "no\n"; }
var_dump(in_array("b", [1, 2]));
