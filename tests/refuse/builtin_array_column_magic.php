<?php
class M { public $a = 1; function __get($n) { return "magic $n"; } function __isset($n) { return $n === "m"; } }
var_dump(array_column([new M], "m")); // refused here
