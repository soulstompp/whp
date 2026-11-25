<?php
class Svc { function run($x, $y) { helper($x); } static function go() { (new Svc)->run("a string longer than fifteen", [1, 2]); } }
function helper($v) { throw new RuntimeException("deep failure", 12); }
echo "start\n";
Svc::go();
