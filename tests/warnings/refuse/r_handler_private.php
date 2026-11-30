<?php
// A private method as the error handler, set from inside its class: PHP finds it again where the
// message is raised, and outside the class throws there.
class C {
    private function hidden($n, $s) { echo "hidden $s\n"; return true; }
    function mine() { return set_error_handler([$this, 'hidden']); } // refused here
    function inside() { $x = $u1; }
}
$o = new C;
var_dump($o->mine());
$o->inside();
$x = $u2;
echo "end\n";
