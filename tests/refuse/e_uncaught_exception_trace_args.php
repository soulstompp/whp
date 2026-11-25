<?php
class Obj {}
function f($s, $i, $fl, $b, $n, $a, $o, $e) { throw new Exception("args shown"); }
f("a string longer than fifteen", 42, 2.5, false, null, ['k' => 1], new Obj, 1e100);
